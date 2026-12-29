# vibegrant: software design

## 1. Purpose

You open the vibegrant app on your phone, create a grant link and paste it to an agent: "get yourself access
via <link>". The agent reads the instructions behind the link, generates a key pair, asks, and polls. You
approve on your phone with your fingerprint. The agent receives a credential only it can decrypt, for a
limited time, revocably. OpenBao mints it; vibegrant holds nothing standing.

Any agent with a shell and HTTPS works, a sandboxed chat included. Nothing is reachable without a link you
issued.

## 2. Principles

- **OpenBao is the authority over the clusters.** It holds the cluster credentials, mints, enforces limits,
  revokes and audits.
- **Nothing answers an agent without a link.** Every path for agents needs a valid grant link; there is nothing
  to probe or spam. The app for the people who approve is the one exception: its sign-in page is at `/app`
  (the bare address redirects there) and gives nothing without a passkey. With `VG_APP_LISTEN` it is not on the
  public listener at all.
- **An approval is a passkey assertion that vibegrant ties to the exact grant shown.**
- **The credential is encrypted to the agent's key**; whoever sees the link, the request or the transcript
  sees only ciphertext.
- **Every grant expires.**
- **Root credentials** (such as smartcards or HSMs) configure vibegrant and OpenBao and serve as break-glass;
  routine work never needs them.

## 3. Concepts

| Term | Meaning |
|---|---|
| **Entitlement** | What can be granted: an OpenBao role, the parameters fixed or left to choose within bounds, the maximum TTL, who may approve. Owned by a team. |
| **Grant link** | Created in the app with a passkey: a URL with an unguessable secret, the entitlements it may be used for, how many requests it accepts, and a short expiry. |
| **Request** | Made through a grant link: entitlement, parameters, TTL, reason, the agent's public key. |
| **Grant** | An approved request: its canonical form and, for each approval, the approver, the time, the hash of the grant approved and the passkey assertion that was verified for it. |
| **Lease** | What OpenBao minted for a grant; revoking the grant revokes it. |
| **Person** | Someone with enrolled passkeys and the app on their phone. |
| **Team** | People who own entitlements and approve their use. |
| **Instance** | One vibegrant in front of one OpenBao, one per trust domain. |

## 4. Flow

1. **Link.** In the app you create a grant link: which entitlements (one, or a set the agent chooses from),
   how many requests (default one), valid for how long (default 15 minutes). Passkey confirms. You paste the
   link to the agent.
2. **Instructions.** `GET <link>` returns plain text for agents: the steps below, the entitlements this link
   allows with their parameters and bounds, and ready-to-run `curl` and `openssl` commands.
3. **Request.** The agent generates a key pair, keeps the private key to itself, and sends
   `POST <link>/requests` with entitlement, parameters, TTL, reason and public key. It gets a request ID.
   Anything outside the link's entitlements or bounds is refused at once and nobody is notified.
4. **Prompt.** A Web Push notification reaches the approvers' phones; tapping it opens the request in the app:
   which link it came through, entitlement, every parameter, the effective permissions in plain terms (writes,
   exec, secret reads, admin marked), TTL, the agent's reason marked as its own words, a fingerprint of its key.
5. **Approve.** Approve, approve narrower (shorter TTL, narrower parameters) or deny; approving takes a passkey assertion
   for a ceremony bound to exactly that grant, finished within five minutes. Where several must approve, an
   approval also counts for a narrower grant that a later approver chooses, never for a wider one.
6. **Mint.** vibegrant calls the entitlement's OpenBao role with the approved parameters and TTL and keeps the
   lease ID.
7. **Delivery.** The agent polls `GET <link>/requests/<id>` until decided and receives the credential
   encrypted to its public key (decryptable with plain `openssl`): a kubeconfig.
   It is delivered once; vibegrant keeps the lease ID, not the credential.
8. **Use.** The agent runs plain `kubectl`. The kubeconfig points at vibegrant's pass-through proxy, so the
   API server stays private; the proxy only accepts tokens it minted.

## 5. Kubernetes

An entitlement is an OpenBao Kubernetes role: a ClusterRole (or generated rules), the namespaces it may be
bound in, and a maximum TTL. A grant's lease is a ServiceAccount with a RoleBinding (or ClusterRoleBinding) and
its token; revoking the lease deletes them. Any ClusterRole can be an entitlement, `cluster-admin` included.

## 6. Entitlements and teams

Entitlements are files in a repository, changed by reviewed, signed commits and loaded by the administrators.
Each names its owning team, its approvers and how many must approve; only members of an entitlement's team
may put it on a grant link. The OpenBao role behind it enforces the same limits, so a request outside them
fails at OpenBao too. Persons are enrolled by an administrator: passkey and app, bound to a name and teams.

## 7. Revocation

The app lists open links and active grants. Revoking a link refuses its pending and future requests; revoking
a grant revokes its lease in OpenBao (its ServiceAccount is deleted) and the proxy drops it at once. A
revocation that OpenBao cannot complete stays `revoking` and is retried until it is done. A grant that ends by
its time has its lease revoked too, in case OpenBao could not delete the ServiceAccount when the lease ended;
its record says when OpenBao confirmed that, and is kept and retried until it does. A lease that was minted
and could not be recorded is listed in KV until it is revoked. None of this is in memory only: a restart
goes on where the records are.

## 8. Audit

vibegrant emits an event for every link, request, decision, mint, failed mint, engine reset, delivery, proxied
request and revocation, with link ID, grant ID, lease ID, key fingerprint, approvers and parameters, to the log store as it
happens. With OpenBao's audit log and the Kubernetes API audit log that answers what an agent did, under which
grant, approved by whom.

## 9. State and deployment

Entitlements, persons, passkeys, push subscriptions, links, requests and leases live in OpenBao KV under the
instance's path; vibegrant is otherwise stateless. One instance per trust domain runs next to its OpenBao as
an ordinary workload. Public: the link paths, the proxy and the app. The app is public by design: a person
approves on the phone, wherever they are, while the agent that asks runs somewhere else. An installation
whose approvers are always on its private network can give the app a listener of its own there.
Metrics and health answers have a listener of their own, which exists only when it is configured and belongs
on the private network; no other listener serves them.
vibegrant authenticates to OpenBao with its workload identity; its policy allows the entitlements' roles and
revocation of its own leases. An installation may add one rule, off by default: a write to the Kubernetes
engine's configuration that can carry no value, with which vibegrant makes the engine read its credential
again when the cluster refuses it.

## 10. Security

| Threat | Mitigation |
|---|---|
| Rogue agents, scanning, spam | Every link and proxy path needs a valid link secret or grant token; without one it answers "not found" (or "too many requests" past the rate limit) and nobody is notified. The token of a grant that ended within the last day is answered "this grant has ended": only its holder can ask, and learns what the next refused call would show anyway. The proxy passes on nothing that a caller says about who it is or where it comes from: it sets the grant's token and the caller's address itself. |
| Sign-in kept busy by a stranger | The app's page and the start of a sign-in or an enrolment answer anyone. Starts are limited per source address and name, and the ones a source has open under a name are its own: starting more discards that source's older ones, and when very many are open in all, those of the source that holds the most. Sources that share an address (one proxy in front of everybody) share those limits; see the open decision in section 12. |
| Connections held open | A listener takes a bounded number of connections and from one source a share of them, speaks HTTP/1.1 only, and gives request headers and the bodies of link and app calls a time limit. Streams through the proxy end with their grant. |
| Metrics or health answers read by an outsider | They are on no public listener. What they hold is counts under fixed words: no person, key, link, request, lease, path or address. |
| Link leaked | Valid for minutes and a set number of requests, limited to its entitlements; every request still needs an approval. The approval shows the start of the requester's key fingerprint, and the link's instructions tell the agent to show its user the same. |
| Request ID or transcript leaked | The credential is encrypted to the agent's key. |
| vibegrant taken over | Mints only entitlement roles within OpenBao's limits, each mint in OpenBao's audit log; holds no root rights. OpenBao does not check approvals, so a taken-over vibegrant can mint those roles without one. It cannot make an approver's passkey assertion; each stored approval keeps the assertion for audit, but that it was given for this grant is vibegrant's own record. |
| Misleading request | The prompt shows the canonical grant and its effects, not the agent's description. |
| Approval replayed | Each assertion answers a one-time challenge that vibegrant ties to one grant and accepts once, within five minutes. |
| Push spoofed | A push carries no authority; the app shows vibegrant's own state. |
| Phone lost | Passkeys need biometrics; an administrator removes them. |
| OpenBao sealed or down | No new grants; existing ones run to expiry. |
| vibegrant's KV path read by someone else | They hold its TLS key, its ACME account key, the key that signs push notifications, the phones' push addresses and unspent enrolment codes; kubeconfigs in requests stay encrypted to their agents. The path is for vibegrant and the administrator who enrols people. |
| OpenBao reachable, its Kubernetes engine refused by the cluster | No new grants; the app says that OpenBao did not create the access, and on every waiting request when that last happened, until it has worked again. Running grants end on time by their token's expiry; their ServiceAccounts and bindings are removed once the engine works again. If the installation allows it, vibegrant has the engine read its credential again and tries once more. |

## 11. Implementation

Rust, one static binary serving the link API, the proxy and the app (a PWA with Web Push and WebAuthn); small
enough for a single-board node. Built and checked with Nix; reproducible, signed releases. Libraries are
chosen by testing candidates for HTTP serving, WebAuthn, Web Push, the OpenBao client, encryption that plain
`openssl` can decrypt, and TLS.

## 12. Owner decisions

- Whether a link may pre-approve: creating a link for one fixed entitlement and TTL already takes your
  passkey, so the request could be granted without a second prompt. Then whoever uses the link first gets the
  access.
- The passkey as approval credential: weaker than the root credential, limited to links, approving and
  revoking.
- How a sign-in is kept available to its person when everybody reaches vibegrant from one address (behind a
  TLS-passthrough proxy the limits and the open sign-in starts are per proxy, so a stranger who starts
  sign-ins under a person's name can still crowd that person out for as long as they keep at it). Two ways,
  which do not exclude each other:
  - Sign-in without a name, with passkeys the phone finds by itself (discoverable credentials). There is then
    no start under a name, so nothing to crowd out per person; the answer that names a person's
    passkey IDs and the difference between known and unknown names go away with it. Cost: every person
    enrols again with a passkey that is stored as discoverable, the sign-in page and the enrolment change,
    and a passkey that a device cannot store that way (some hardware keys with full storage) cannot be used.
  - The PROXY protocol from named proxies, so that limits and connection shares follow the real client also
    through TLS passthrough. Cost: the proxy has to speak it and every connection has to come through it (a
    direct caller could claim any address), one more thing to configure wrongly, and a stranger with many
    addresses is only slowed down, not shut out.
- Whether the agent holds the Kubernetes token at all. The restrictive way: the kubeconfig carries a token of
  vibegrant's own that is worth nothing at the API server, and the proxy puts the real one in. An agent that
  leaks its kubeconfig then leaks nothing that works anywhere but through the proxy, and a revocation is
  complete the moment the proxy drops the grant. Cost: vibegrant stores every live token (today it keeps a
  hash), so its KV path and its memory become worth as much as all running grants. The other way is today's:
  the agent holds the real token and the proxy only compares it; nothing to steal from vibegrant, but the
  token works for whoever reaches the API server directly until its lease is revoked.
- Whether vibegrant may list its own leases in OpenBao, to find and revoke one that a mint created without
  an answer reaching vibegrant. The restrictive way: no; vibegrant revokes only leases it was told the ID of,
  and a mint that got no answer is reported for an administrator to look up
  (`bao list sys/leases/lookup/kubernetes/creds/<role>`). Cost: such a lease lives until its TTL ends. The other way:
  the policy allows `sys/leases/lookup/kubernetes/creds/vibegrant-*` with `list`, which in OpenBao needs
  `sudo` on that path. Cost: a `sudo` capability in the policy of a public-facing service.
- Which entitlements exist and their maximum TTLs.
