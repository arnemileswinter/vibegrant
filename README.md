# vibegrant

Kubernetes access for agents, approved by a person on their phone and minted by OpenBao.

1. In the vibegrant app you create a grant link (passkey) and paste it to an agent: "get yourself access via
   this link".
2. The agent reads the instructions behind the link, makes a key pair, asks for an entitlement and polls.
3. Your phone shows the request; you approve with your passkey.
4. OpenBao's Kubernetes secrets engine mints a ServiceAccount token. The agent receives a kubeconfig encrypted
   to its own key and runs plain `kubectl` through vibegrant's proxy, so the API server stays private.

Without a valid link no path for agents answers. The one other thing on the public name is the app for the
people who approve: its sign-in page is at `/app`, and the bare address leads there (with `VG_APP_LISTEN` the
app has a listener of its own, and the public one answers nothing without a link). Grants expire on their own
and can be revoked from the app at once. Design: [docs/design.md](docs/design.md).

## Run

One container per cluster, next to OpenBao, with its own public name. vibegrant terminates TLS itself and gets
its certificate by ACME TLS-ALPN-01, so it only needs port 443 (a TLS-passthrough proxy in front is fine).

Image: `ghcr.io/arnemileswinter/vibegrant`, multi-arch, by digest; every image carries a GitHub build
provenance attestation (`gh attestation verify oci://ghcr.io/arnemileswinter/vibegrant@<digest> -R arnemileswinter/vibegrant`).

| Variable | Default | Meaning |
|---|---|---|
| `VG_PUBLIC_URL` | required | Public origin, e.g. `https://grant.example.org`; also the passkey relying party |
| `VG_LISTEN` | `0.0.0.0:8443` | Listen address |
| `VG_APP_LISTEN` | none | A second listen address for the app (`/app`). When set, the app is served only there and not on `VG_LISTEN`, so it can stay on a private network. `VG_LISTEN` then answers nothing without a link, its root included. It uses the same TLS mode and certificate; people must still open it under the public name (the passkeys' relying party), for example through split DNS |
| `VG_TLS` | `acme` | `acme`, or `off` for plain HTTP behind a terminating proxy |
| `VG_ACME_PRODUCTION` | `true` | `false` uses Let's Encrypt staging |
| `VG_BAO_ADDR` | required | OpenBao address |
| `VG_BAO_CACERT` | none | CA for OpenBao |
| `VG_BAO_AUTH_ROLE` | `vibegrant` | Role of OpenBao's `auth/kubernetes` |
| `VG_BAO_TOKEN` | none | A fixed OpenBao token instead of the Kubernetes login; for development |
| `VG_BAO_KV_MOUNT`, `VG_BAO_KV_PREFIX` | `kv`, `vibegrant` | Where vibegrant keeps its state (KV v2) |
| `VG_BAO_ENGINE_RESET` | `false` | `true`: when the cluster refuses the credential of OpenBao's Kubernetes engine, vibegrant has the engine read it again and tries once more. Needs one more rule in vibegrant's policy; see "When the cluster refuses the engine's credential" |
| `VG_KUBE_API` | `https://kubernetes.default.svc` | API server the proxy forwards to |
| `VG_KUBE_CA` | in-cluster CA | Its CA |
| `VG_GRANT_NAMESPACE` | `vibegrant` | Namespace of the ServiceAccounts of cluster-wide grants |
| `VG_ENTITLEMENTS` | `/etc/vibegrant/entitlements.toml` | The catalogue |
| `VG_PUSH_CONTACT` | required | VAPID contact for push services (`mailto:` or `https:`) |
| `VG_PUSH_HOSTS` | `fcm.googleapis.com`, `jmt17.google.com`, `updates.push.services.mozilla.com`, `*.push.apple.com`, `*.notify.windows.com` | Hosts a browser's push subscription may point to, comma-separated; `*.name` covers every host below `name`. vibegrant sends notifications nowhere else |
| `VG_RATE_LINK` | `600` | Calls per minute and source address to the link paths (`/l/...`); more get `429`. `0` turns it off |
| `VG_RATE_SIGNIN` | `30` | Starts of a sign-in or an enrolment per minute, source address and person name; one source may start ten times as many across all names. `0` turns it off |
| `VG_TRUSTED_PROXIES`, `VG_CLIENT_ADDR_HEADER` | none | Addresses or CIDRs of the proxies in front of vibegrant (comma-separated), and the header in which they name the client (for example `X-Forwarded-For`). Set both or neither |
| `VG_MAX_CONNECTIONS` | `1024` | Connections open at once, per listener; one more is closed at once |
| `VG_MAX_CONNECTIONS_PER_SOURCE` | a quarter of `VG_MAX_CONNECTIONS` | Of those, the connections one source address may hold (an IPv6 `/64` is one source); one more is closed at once. `0`: no bound per source |
| `VG_METRICS_LISTEN` | none | An address for metrics and health answers (`/metrics`, `/livez`, `/readyz`), for example `0.0.0.0:9090`: plain HTTP, no sign-in. Unset, they are served nowhere. No other listener serves them; keep this one on the private network |

The rate limits count per source address, which is the peer of the connection. Behind a proxy that is the
proxy, so everybody who comes through it shares the limits: sign-in starts are counted per name for that
reason, and a caller who tries one name cannot use up the allowance of another, but the totals are shared.
If the proxy speaks HTTP to vibegrant (`VG_TLS=off`), name it in `VG_TRUSTED_PROXIES` and set
`VG_CLIENT_ADDR_HEADER`; the limits then follow the client the proxy names. Only do this when every
connection really comes through that proxy and the proxy sets the header itself (appending to
`X-Forwarded-For`, or overwriting a single-value header): a caller who can reach vibegrant from a trusted
address directly can write any client address into the header and so escape the limits. A TLS-passthrough
proxy cannot add a header; there the limits stay per proxy.

The share of connections per source always counts the peer of the connection, never a header. Behind any
proxy that is the proxy: all clients together then get `VG_MAX_CONNECTIONS_PER_SOURCE` connections, each
running `kubectl exec`, `logs -f` or watch holding one. Set it to what the proxy may open (`0`: the whole of
`VG_MAX_CONNECTIONS`) and bound the connections per client at the proxy, which is the only place that sees
them.

vibegrant speaks HTTP/1.1 only; a connection that opens with HTTP/2 is closed. A connection that does not
send its request headers within 30 seconds is closed, also an idle kept-alive one. The body of a call to a
link or to the app has 10 seconds to arrive. Streams in progress through the proxy (exec, logs, watch) are
not timed; they end with their grant.

Without a link, a grant's token or a sign-in, the public listener answers these and nothing else: the page
of the app and its files (`/`, `/app`, `/app/`, the script, the style sheet, the manifest, the icons, the
service worker), the four calls that start and finish an enrolment and a sign-in (`/app/api/enrol/*`,
`/app/api/login/*`), and `/app/api/logout`. A sign-in start answers every name alike, with passkey IDs: the
real ones for a person who has passkeys, made-up ones that stay the same for any other name. With
`VG_APP_LISTEN` all of that is on the app's listener, and the public one answers `404` to everything
without a link or a token.

### kubectl through the proxy

The kubeconfig's `server` is `<public URL>/k8s/<request id>`. Typed commands and discovery are built below that
address. `kubectl get --raw <path>` replaces the whole path of `server` with `<path>`, so the call no longer
names its grant and gets the `404` of any call without one. The path of `server` goes in front:
`kubectl get --raw /k8s/<request id>/apis/batch/v1/namespaces/shop/cronjobs`. The link's instructions say so.

For a day after a grant has ended (its time is up, or it was revoked), the proxy answers a call that carries
that grant's own token with `401` and a Kubernetes `Status`, "this grant has ended; ask for a new one through a
new link", which `kubectl` prints as `You must be logged in to the server (...)`. Where `kubectl` first asks for
the API groups it prints its own text for a `401` instead. Any other call to a grant that has ended, with no
token or another one, gets `404` like a grant that never was. vibegrant keeps the SHA-256 of the token for
this, in memory, as the grant's record in OpenBao does.

### Serving under a path

`VG_PUBLIC_URL` may have a path, for example `https://example.org/vibegrant`. Links, the proxy address in the
kubeconfig, the app (`/vibegrant/app/`) and its session cookie then all live below that path, and vibegrant
answers there and at the root, so the proxy in front may strip the path before it forwards a request or keep
it. The app reads the path from one tag that vibegrant writes into its page
(`<meta name="vibegrant-root" content="/vibegrant/">`) and has no address of its own built in.

A path does not separate vibegrant from what else the host serves. To a browser, every page of
`https://example.org` is the same origin: a script on any of them can call the app's API with the session
of a signed-in person, read the answers, and ask for a passkey check under the host's name. The cookie's
path and the same-origin check do not stop that. Serve vibegrant under a path only on a host where you
would trust every other page with an approval; otherwise give it a name of its own.

vibegrant itself needs no Kubernetes permissions; OpenBao's Kubernetes engine creates and deletes the
ServiceAccounts.

### Metrics and health

With `VG_METRICS_LISTEN` set, vibegrant answers on that address, and only there:

- `/livez`: `200` while the process runs.
- `/readyz`: `200` when OpenBao is reachable, unsealed, and accepts vibegrant's login and a read of its
  storage; `503` otherwise, with the reason in the log. An answer stands for five seconds, so however often it
  is probed, OpenBao is asked once in that time.
- `/metrics`: OpenMetrics text, as Prometheus scrapes it.

| Metric | Labels | Meaning |
|---|---|---|
| `vibegrant_events_total` | `event` | Audit events by kind: `link_created`, `link_revoked`, `request_created`, `approved` (one per approval), `denied`, `lapsed` (a request nobody decided within the hour), `expired` (a grant whose time was up), `lease_ended` (OpenBao confirmed that such a grant's lease is gone), `minted`, `delivered`, `revoke_requested`, `revoked`, `stream_cut`, `refused_ended` (a call with the token of a grant that has ended), `signed_in`, `session_ended`, `passkey_enrolled`, `passkey_removed`, `engine_reset` (`VG_BAO_ENGINE_RESET` at work), `push_subscribed`, `push_unsubscribed`; `other` for a kind that is not in this list |
| `vibegrant_mint_failures_total` | `fault` | Approvals after which OpenBao was reached and did not create the access: `credential` (the cluster refused the credential of OpenBao's Kubernetes engine), `engine`, `refused`, `denied`, `missing`, `unanswered`, `malformed`; `other` for a fault that is not in this list |
| `vibegrant_engine_refused` | | `1` while the cluster refused the engine's credential and nothing has worked since, as this instance saw it; what the app shows to people who are signed in |
| `vibegrant_revocations_pending` | | Revocations that OpenBao has not completed yet: the proxy has cut the grant off, its ServiceAccount is still there |
| `vibegrant_leases_unrevoked` | | Leases of no live grant that OpenBao has not confirmed gone: of grants whose time is up, and of mints that could not be recorded |
| `vibegrant_openbao_calls_total` | `op`, `outcome` | Calls to OpenBao. `op`: `login`, `kv_read`, `kv_write`, `kv_list`, `kv_delete`, `mint`, `revoke`, `engine_reset`. `outcome`: `ok`, `conflict` (a check-and-set write that starts over), `denied` (403), `refused` (another 4xx), `failed` (5xx, a sealed OpenBao among them), `unreachable` (no answer) |
| `vibegrant_openbao_call_seconds` | `op` | Histogram of the time those calls took |
| `vibegrant_proxied_requests_total` | `code` | Calls forwarded to the API server, by class of the answer's status (`2xx` to `5xx`; no answer from the API server counts as `5xx`) |
| `vibegrant_signin_failures_total` | | Sign-ins whose passkey answer was not accepted |
| `vibegrant_rate_limited_total` | `route` | Calls answered `429`: `link`, `signin` |
| `vibegrant_connections` | | Connections open on the public and the app listener |
| `vibegrant_connections_refused_total` | | Connections closed on arrival because a listener was full (`VG_MAX_CONNECTIONS`) |
| `vibegrant_grants_live` | | Grants the proxy serves |

Every label value is one of the fixed words above: no name of a person, no key, no ID of a link, request or
lease, no path and no address. The listener has no sign-in and no TLS; admit only the monitoring and the
kubelet to it (a NetworkPolicy, or a loopback address with a sidecar).

```yaml
# The container
env:
  - name: VG_METRICS_LISTEN
    value: "0.0.0.0:9090"
ports:
  - name: metrics
    containerPort: 9090
livenessProbe:
  httpGet: { path: /livez, port: metrics }
readinessProbe:
  httpGet: { path: /livez, port: metrics }
```

A pod that is not ready is taken out of its Service, and with it the proxy that agents with a live grant go
through. Grants run on to their end while OpenBao is away, so the probes above ask `/livez` and `/readyz` is
left to the monitoring. Probe `/readyz` for readiness only where an instance without OpenBao should get no
calls at all.

```yaml
# Prometheus
scrape_configs:
  - job_name: vibegrant
    static_configs:
      - targets: ["vibegrant.vibegrant.svc:9090"]

# Rules
groups:
  - name: vibegrant
    rules:
      - alert: VibegrantCannotCreateAccess
        expr: increase(vibegrant_mint_failures_total[15m]) > 0 or vibegrant_engine_refused == 1
      - alert: VibegrantCannotRemoveAccess
        expr: vibegrant_revocations_pending + vibegrant_leases_unrevoked > 0
        for: 15m
      - alert: VibegrantWithoutOpenBao
        expr: sum(rate(vibegrant_openbao_calls_total{op="kv_list", outcome=~"unreachable|failed|denied"}[5m])) > 0
        for: 5m
```

vibegrant lists its storage once a minute, so the last rule also fires when nobody asks for anything. The
gauges of revocations and leases count what the records in OpenBao name, read at start and at every sweep:
a restart does not set them to zero, and they fall only when OpenBao has confirmed that a lease is gone.

The listener takes 16 connections at once, enough for a scraper and the probes of a kubelet.

### Catalogue

```toml
[persons.alice]
teams = ["ops"]

[entitlements.read]
description = "Read the cluster"
permissions = "get, list, watch on everything except Secrets"
role = "vibegrant-read"          # OpenBao role kubernetes/roles/vibegrant-read
cluster_wide = true              # ClusterRoleBinding; false: RoleBinding in the requested namespace
max_ttl = "8h"
approvers = ["team:ops"]         # persons or team:<name>
quorum = 1

[entitlements.operate]
description = "Operate one app"
permissions = "read, exec, logs, restart"
role = "vibegrant-operate"
namespaces = ["shop", "blog"]    # "*" for any
max_ttl = "2h"
approvers = ["alice"]
marks = ["exec", "writes"]       # flagged on the approval page: writes, exec, secrets, admin, node
```

### OpenBao

```sh
# Kubernetes engine and one role per entitlement; the role's limits are the hard ones.
bao secrets enable kubernetes
bao write kubernetes/config kubernetes_host=https://kubernetes.default.svc
bao write kubernetes/roles/vibegrant-read kubernetes_role_type=ClusterRole kubernetes_role_name=view \
  allowed_kubernetes_namespaces=vibegrant token_max_ttl=8h token_default_ttl=1h

# vibegrant's own login and policy.
bao policy write vibegrant - <<'HCL'
path "kubernetes/creds/vibegrant-*" { capabilities = ["update"] }
path "sys/leases/revoke" {
  capabilities = ["update"]
  allowed_parameters = { "lease_id" = ["kubernetes/creds/vibegrant-*"] }
}
path "kv/data/vibegrant/*" { capabilities = ["create", "read", "update", "delete"] }
path "kv/metadata/vibegrant/*" { capabilities = ["list", "read", "delete"] }
HCL
bao write auth/kubernetes/role/vibegrant bound_service_account_names=vibegrant \
  bound_service_account_namespaces=vibegrant token_policies=vibegrant token_ttl=1h
```

vibegrant writes its records with KV v2 check-and-set (`cas`), which the policy above already allows. KV v2
keeps old versions of every entry, and an old version of a request can still hold the encrypted kubeconfig
after it was delivered or revoked. Give vibegrant a KV mount of its own and keep one version:

```sh
bao secrets enable -path=vibegrant-kv -version=2 kv
bao write vibegrant-kv/config max_versions=1      # then VG_BAO_KV_MOUNT=vibegrant-kv, and the policy paths to match
```

A TTL is at least 10 minutes, in whole seconds: Kubernetes issues no shorter token.

The first rule of the policy lets vibegrant choose, per mint, whether a role is bound in one namespace or
across the cluster (`cluster_role_binding`). The catalogue decides that for every request, but OpenBao would
also accept the other choice from a vibegrant that was taken over: a role meant for one namespace, bound
cluster-wide. For every role of an entitlement that is not `cluster_wide`, add a rule that refuses it (the
longer path wins over the one with `*`):

```hcl
path "kubernetes/creds/vibegrant-shop" {
  capabilities = ["update"]
  denied_parameters = { "cluster_role_binding" = [true] }
}
```

Whoever can read vibegrant's KV path holds what vibegrant holds: the private key of its TLS certificate and
of its ACME account, the key that signs its push notifications, every phone's push address and keys, and
enrolment codes that are not spent yet (with one, a passkey of their own under that person's name). Passkeys
are public keys, and a kubeconfig in a request is encrypted to its agent. Nobody but vibegrant and the
administrator who enrols people needs that path. Use an `https` address for `VG_BAO_ADDR` unless OpenBao is
reached over a link that is private by other means: vibegrant's token and all of the above travel over it.

With only `kubernetes_host` set, the engine acts as OpenBao's own ServiceAccount, with the token and the CA
that are mounted into OpenBao's pod. That ServiceAccount needs the rights to create and delete what a grant
is made of, and no more: ServiceAccounts and their tokens only in the namespaces where grants live, and
`bind` only on the ClusterRoles that entitlements grant. For the role above (here for an OpenBao installed as
`openbao` in the namespace `openbao`):

```yaml
# In VG_GRANT_NAMESPACE, where the ServiceAccounts of cluster-wide grants live.
apiVersion: rbac.authorization.k8s.io/v1
kind: Role
metadata:
  name: openbao-kubernetes-engine
  namespace: vibegrant
rules:
  - apiGroups: [""]
    resources: ["serviceaccounts"]
    verbs: ["create", "delete"]
  - apiGroups: [""]
    resources: ["serviceaccounts/token"]
    verbs: ["create"]
---
apiVersion: rbac.authorization.k8s.io/v1
kind: RoleBinding
metadata:
  name: openbao-kubernetes-engine
  namespace: vibegrant
roleRef:
  apiGroup: rbac.authorization.k8s.io
  kind: Role
  name: openbao-kubernetes-engine
subjects:
  - kind: ServiceAccount
    name: openbao
    namespace: openbao
---
apiVersion: rbac.authorization.k8s.io/v1
kind: ClusterRole
metadata:
  name: openbao-kubernetes-engine
rules:
  - apiGroups: ["rbac.authorization.k8s.io"]
    resources: ["clusterrolebindings"]
    verbs: ["create", "delete"]
  - apiGroups: ["rbac.authorization.k8s.io"]
    resources: ["clusterroles"]
    resourceNames: ["view"]
    verbs: ["bind"]
---
apiVersion: rbac.authorization.k8s.io/v1
kind: ClusterRoleBinding
metadata:
  name: openbao-kubernetes-engine
roleRef:
  apiGroup: rbac.authorization.k8s.io
  kind: ClusterRole
  name: openbao-kubernetes-engine
subjects:
  - kind: ServiceAccount
    name: openbao
    namespace: openbao
```

An entitlement that is not `cluster_wide` needs the same Role and RoleBinding in each namespace it names, with
one more rule there: `create` and `delete` on `rolebindings`. With `namespaces = ["*"]` those rules have to be
in the ClusterRole, and OpenBao can then create a token for any ServiceAccount in the cluster. `delete` on
ClusterRoleBindings cannot be limited to the engine's own: their names are generated.

#### When the cluster refuses the engine's credential

OpenBao's Kubernetes engine (up to 2.7.4, [openbao/openbao#4465](https://github.com/openbao/openbao/issues/4465))
builds its Kubernetes client once and keeps the ServiceAccount token it read then. The kubelet replaces the
token in the pod after 80 % of its life; the engine does not take up the new one. Once the API server no longer
accepts the old token, it answers the engine with `Unauthorized`, and OpenBao can neither create access nor
delete what it created. When that is depends on the cluster:

- A kube-apiserver with its default `--service-account-extend-token-expiration=true` accepts the tokens of
  pods for up to a year, so it shows late or never.
- A cluster that enforces the expiry of ServiceAccount tokens (that flag set to `false`, or an API server
  that has no such extension) refuses the token when it ends: at most an hour after the engine built its
  client where pod tokens live an hour, and as early as 12 minutes after.

How it shows:

- The app says that OpenBao did not create the access, with a reference. Nothing is approved. Until creating
  access has worked again, every waiting request says when it last failed.
- vibegrant's log has the reference with the line "the access could not be created" and says that the
  engine's credential was refused; the event is `mint_failed` with `fault=credential`.
- OpenBao's audit log shows the answer 500 to `kubernetes/creds/<role>`, with `Unauthorized` in its text.

A write to `kubernetes/config` makes the engine build a new client with the token that is in the pod now.
OpenBao keeps every value that a write leaves out, so a write without values changes nothing else:

```sh
bao write -f kubernetes/config
```

That holds until the token read then ends. To run unattended there are three ways. None is in force unless
you choose it:

- **vibegrant does that write when it is needed.** With `VG_BAO_ENGINE_RESET=true`, a mint or a revocation
  that fails because the engine's credential was refused is followed by one write to `kubernetes/config`
  without values and one more try; the event is `engine_reset`. The approval that met the failure goes
  through. vibegrant's policy needs one more rule, which allows that write and no parameter with it, so
  vibegrant can neither point the engine at another API server nor give it another credential, and cannot
  read or delete the configuration:

  ```hcl
  path "kubernetes/config" {
    capabilities = ["update"]
    denied_parameters = { "*" = [] }
  }
  ```

  Cost: vibegrant's policy reaches a second path of the engine.
- **A job of its own does that write on a timer**, more often than a fifth of a pod token's life (every
  5 minutes where tokens live an hour). It needs an OpenBao identity of its own with only the rule above.
  vibegrant's policy stays as it is. Cost: one more identity and one more thing that can stop, and a failure
  shows only after it stopped.
- **A fixed `service_account_jwt` in `kubernetes/config`.** Cost: a long-lived credential that can create
  ClusterRoleBindings, kept in OpenBao's storage, and to be replaced by hand.

An OpenBao whose engine takes up the replaced token needs none of them. No released version does.

Grants still end on time while the engine's credential is refused: the proxy stops serving them, and the
token ends by itself. What stays behind is the ServiceAccount and its binding, until OpenBao can delete them.
vibegrant asks OpenBao to revoke the lease of every grant that ends, and keeps asking each minute while that
fails, also after a restart: the grant's record says `lease_ended` once OpenBao has confirmed it, and a record
without it is kept and retried however old it is. A lease that was minted and could not be recorded is kept
in `state/leases` in vibegrant's storage until it is revoked. To see what is left:

```sh
bao list sys/leases/lookup/kubernetes/creds/vibegrant-read     # leases that have not ended
kubectl get serviceaccounts,rolebindings -A | grep '/v-'       # what the engine created
kubectl get clusterrolebindings | grep '^v-'
```

### Enrolling a person

An administrator writes a one-time code; the person opens the public URL (it leads to `/app`), enters name and
code and registers a passkey, then turns on notifications (on iOS after adding the app to the home screen).

```sh
code=$(openssl rand -hex 8); echo "$code"
echo "{\"v\":{\"code\":\"$code\",\"expires\":$(( $(date +%s) + 3600 ))}}" | bao kv put kv/vibegrant/enrol/alice -
```

A code has at least 16 characters and works once: it is spent when the passkey is stored, not when it is
typed. A person's name is part of a storage path, so it cannot contain `/ \ ? # %`.

To take a passkey away (a lost phone), remove it from `kv/vibegrant/persons/<name>`. Sessions opened with it
end within a minute. Remove the phone's entry under `push` in the same record too.

## Develop

`nix develop`, then `cargo test`. `nix flake check` runs tests, clippy and rustfmt; CI runs it on amd64 and
arm64. Releases come from release-please; every main commit also publishes `sha-<commit>` images.

## Licence

Apache-2.0.
