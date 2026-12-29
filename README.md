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

The rate limits count per source address, which is the peer of the connection. Behind a proxy that is the
proxy, so everybody who comes through it shares the limits: sign-in starts are counted per name for that
reason, and a caller who tries one name cannot use up the allowance of another, but the totals are shared.
If the proxy speaks HTTP to vibegrant (`VG_TLS=off`), name it in `VG_TRUSTED_PROXIES` and set
`VG_CLIENT_ADDR_HEADER`; the limits then follow the client the proxy names. Only do this when every
connection really comes through that proxy and the proxy sets the header itself (appending to
`X-Forwarded-For`, or overwriting a single-value header): a caller who can reach vibegrant from a trusted
address directly can write any client address into the header and so escape the limits. A TLS-passthrough
proxy cannot add a header; there the limits stay per proxy.

A connection that does not send its request headers within 30 seconds is closed, also an idle kept-alive
one. Streams in progress (exec, logs, watch) are not timed; they end with their grant.

### Serving under a path

`VG_PUBLIC_URL` may have a path, for example `https://example.org/vibegrant`. Links, the proxy address in the
kubeconfig, the app (`/vibegrant/app/`) and its session cookie then all live below that path, and vibegrant
answers there and at the root, so the proxy in front may strip the path before it forwards a request or keep
it. The app reads the path from one tag that vibegrant writes into its page
(`<meta name="vibegrant-root" content="/vibegrant/">`) and has no address of its own built in.

vibegrant itself needs no Kubernetes permissions; OpenBao's Kubernetes engine creates and deletes the
ServiceAccounts.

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

With only `kubernetes_host` set, the engine acts as OpenBao's own ServiceAccount, with the token and the CA
that are mounted into OpenBao's pod. That ServiceAccount needs the rights to create and delete what a grant
is made of, and `bind` on every ClusterRole an entitlement grants (here `view`, in namespace and name of an
OpenBao installed as `openbao`):

```yaml
apiVersion: rbac.authorization.k8s.io/v1
kind: ClusterRole
metadata:
  name: openbao-kubernetes-engine
rules:
  - apiGroups: [""]
    resources: ["serviceaccounts"]
    verbs: ["create", "delete"]
  - apiGroups: [""]
    resources: ["serviceaccounts/token"]
    verbs: ["create"]
  - apiGroups: ["rbac.authorization.k8s.io"]
    resources: ["rolebindings", "clusterrolebindings"]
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

#### Clusters that enforce ServiceAccount token expiry

OpenBao's Kubernetes engine (up to 2.7.4, [openbao/openbao#4465](https://github.com/openbao/openbao/issues/4465))
builds its Kubernetes client once and keeps the ServiceAccount token it read then. The kubelet replaces the
token in the pod before it ends; the engine does not take up the new one. Where the API server issues pod
tokens with their real lifetime of about an hour (kube-apiserver with
`--service-account-extend-token-expiration=false`, as the CIS benchmark asks), the API server answers the
engine with `Unauthorized` about an hour after the engine's first use. From then on OpenBao can neither
create access nor delete what it created.

How it shows:

- The app says that OpenBao could not create the access, with a reference, and warns on every waiting
  request until the engine has worked again. Nothing is approved.
- vibegrant's log has the reference with the line "the access could not be created" and says that the
  engine's credential was refused; the event is `mint_failed` with `fault=credential`.
- OpenBao's audit log shows the answer 500 to `kubernetes/creds/<role>`.

Repair, by an administrator of OpenBao: write the engine's configuration again with the values it has. The
engine then builds a new client with the token that is in the pod now. It holds until that token ends, which
is less than an hour.

```sh
bao write kubernetes/config kubernetes_host=https://kubernetes.default.svc
```

vibegrant cannot do this itself: its policy does not reach `kubernetes/config`. To run unattended on such a
cluster, one of these is needed. Each has its cost:

- A job of its own that repeats the write above more often than a token lives (the kubelet replaces a token
  after 80 % of its life, so every 5 minutes leaves room). It needs an OpenBao identity whose policy allows
  that one write and pins the value, so that it cannot point the engine elsewhere. Cost: one more identity
  and one more thing that can stop.

  ```hcl
  path "kubernetes/config" {
    capabilities = ["update"]
    allowed_parameters = { "kubernetes_host" = ["https://kubernetes.default.svc"] }
  }
  ```

- A fixed `service_account_jwt` in `kubernetes/config`. Cost: a long-lived credential that can create
  ClusterRoleBindings, kept in OpenBao's storage, and to be replaced by hand.
- An OpenBao whose engine takes up the replaced token. No released version does.

Grants still end on time while the engine fails: the proxy stops serving them, and the token ends by itself.
What stays behind is the ServiceAccount and its binding, until OpenBao can delete them. vibegrant asks OpenBao
to revoke the lease of every grant that ends, and keeps asking each minute while that fails (until vibegrant
restarts; OpenBao retries on its own as well). To see what is left:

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
