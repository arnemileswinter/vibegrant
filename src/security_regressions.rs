//! Regression tests from the security review. Each asserts the CORRECT behaviour and fails on the code as
//! reviewed. They run against a small in-process stand-in for OpenBao (KV v2 with versions, the Kubernetes
//! secrets engine and lease revocation); a real OpenBao was not involved.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex as StdMutex, OnceLock},
    time::Duration,
};

use axum::{
    Router,
    body::Bytes,
    extract::State as AxState,
    http::{Method, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};

use super::*;
use crate::config::Tls;

#[derive(Default)]
pub(crate) struct Mock {
    /// key -> versions, oldest first (KV v2 keeps versions; `?version=N` reads one).
    pub(crate) kv: BTreeMap<String, Vec<Value>>,
    pub(crate) mints: Vec<Value>,
    pub(crate) revoked: Vec<String>,
    pub(crate) down: bool,
    pub(crate) fail_put_of: Option<String>,
    /// Further entries whose writes fail.
    pub(crate) fail_puts_of: Vec<String>,
    pub(crate) fail_revoke: bool,
    /// The status and body the Kubernetes engine answers a mint with, instead of minting.
    pub(crate) fail_mint: Option<(u16, String)>,
    /// The mint is answered later than vibegrant waits.
    pub(crate) slow_mint: bool,
    /// Writes to `kubernetes/config` that were taken. Each ends `fail_mint` and `fail_revoke`, as a refused
    /// credential ends when the engine reads the current one.
    pub(crate) resets: usize,
    /// vibegrant's policy does not allow that write.
    pub(crate) reset_denied: bool,
    pub(crate) slow_put_of: Option<String>,
}

pub(crate) type Shared0 = Arc<StdMutex<Mock>>;

const DATA: &str = "/v1/kv/data/vibegrant/";
const META: &str = "/v1/kv/metadata/vibegrant/";

async fn bao(AxState(m): AxState<Shared0>, method: Method, uri: Uri, body: Bytes) -> Response {
    let path = uri.path().to_owned();
    let version: Option<usize> = uri
        .query()
        .and_then(|q| q.split('&').find_map(|kv| kv.strip_prefix("version=")))
        .and_then(|v| v.parse().ok());
    let slow = {
        let g = m.lock().unwrap();
        if g.down {
            return (StatusCode::SERVICE_UNAVAILABLE, r#"{"errors":["sealed"]}"#).into_response();
        }
        if g.slow_mint && path.starts_with("/v1/kubernetes/creds/") {
            Some(Duration::from_millis(2500))
        } else {
            matches!((&g.slow_put_of, path.strip_prefix(DATA)), (Some(k), Some(p)) if k == p && method == Method::POST)
                .then_some(Duration::from_millis(400))
        }
    };
    if let Some(slow) = slow {
        tokio::time::sleep(slow).await;
    }
    let mut g = m.lock().unwrap();
    if let Some(key) = path.strip_prefix(DATA) {
        return match method.as_str() {
            "GET" => match g.kv.get(key) {
                Some(vs) => {
                    let n = version.unwrap_or(vs.len());
                    match vs.get(n.wrapping_sub(1)) {
                        Some(v) => axum::Json(json!({"data": {"data": v, "metadata": {"version": n}}})).into_response(),
                        None => StatusCode::NOT_FOUND.into_response(),
                    }
                }
                None => StatusCode::NOT_FOUND.into_response(),
            },
            "POST" | "PUT" => {
                if g.fail_put_of.as_deref() == Some(key) || g.fail_puts_of.iter().any(|k| k == key) {
                    return (StatusCode::INTERNAL_SERVER_ERROR, r#"{"errors":["storage"]}"#).into_response();
                }
                let v: Value = serde_json::from_slice(&body).unwrap();
                // Check-and-set as KV v2 does it: `cas` must be the current version (0: no entry yet).
                let current = g.kv.get(key).map_or(0, Vec::len) as u64;
                if v["options"]["cas"].as_u64().is_some_and(|cas| cas != current) {
                    return (
                        StatusCode::BAD_REQUEST,
                        r#"{"errors":["check-and-set parameter did not match the current version"]}"#,
                    )
                        .into_response();
                }
                g.kv.entry(key.to_owned()).or_default().push(v["data"].clone());
                axum::Json(json!({"data": {"version": g.kv[key].len()}})).into_response()
            }
            _ => StatusCode::METHOD_NOT_ALLOWED.into_response(),
        };
    }
    if let Some(key) = path.strip_prefix(META) {
        return match method.as_str() {
            "LIST" => {
                let dir = format!("{}/", key.trim_end_matches('/'));
                let keys: Vec<String> =
                    g.kv.keys()
                        .filter_map(|k| k.strip_prefix(&dir))
                        .map(|k| k.split('/').next().unwrap().to_owned())
                        .collect();
                if keys.is_empty() {
                    StatusCode::NOT_FOUND.into_response()
                } else {
                    axum::Json(json!({"data": {"keys": keys}})).into_response()
                }
            }
            "DELETE" => {
                g.kv.remove(key);
                StatusCode::NO_CONTENT.into_response()
            }
            _ => StatusCode::METHOD_NOT_ALLOWED.into_response(),
        };
    }
    if path == "/v1/kubernetes/config" {
        if g.reset_denied {
            return (
                StatusCode::FORBIDDEN,
                r#"{"errors":["1 error occurred:\n\t* permission denied\n\n"]}"#,
            )
                .into_response();
        }
        // The policy the README gives for this write denies every parameter.
        assert_eq!((method.as_str(), &body[..]), ("POST", &b"{}"[..]));
        g.resets += 1;
        g.fail_mint = None;
        g.fail_revoke = false;
        return StatusCode::NO_CONTENT.into_response();
    }
    if let Some(role) = path.strip_prefix("/v1/kubernetes/creds/") {
        if let Some((status, text)) = g.fail_mint.clone() {
            return (StatusCode::from_u16(status).unwrap(), text).into_response();
        }
        let req: Value = serde_json::from_slice(&body).unwrap();
        g.mints.push(req);
        let n = g.mints.len();
        return axum::Json(json!({
            "lease_id": format!("kubernetes/creds/{role}/{n}"),
            "data": {"service_account_token": format!("tok-{n}"), "service_account_name": format!("sa-{n}")},
        }))
        .into_response();
    }
    if path == "/v1/sys/leases/revoke" {
        if g.fail_revoke {
            // As OpenBao answers when the cluster refuses the credential of its Kubernetes engine.
            return (
                StatusCode::BAD_REQUEST,
                r#"{"errors":["failed to revoke entry: resp: (*logical.Response)(nil) err: 1 error occurred:\n\t* failed to delete ServiceAccount 'vibegrant/v-x': Unauthorized\n\n"]}"#,
            )
                .into_response();
        }
        let req: Value = serde_json::from_slice(&body).unwrap();
        g.revoked.push(req["lease_id"].as_str().unwrap().to_owned());
        return StatusCode::NO_CONTENT.into_response();
    }
    StatusCode::NOT_FOUND.into_response()
}

const CATALOGUE: &str = r#"
[persons.alice]
[persons.bob]
[persons.carol]

[entitlements.read]
description = "Read the cluster"
permissions = "get, list, watch"
role = "vibegrant-read"
cluster_wide = true
max_ttl = "8h"
approvers = ["alice"]

[entitlements.operate]
description = "Operate a namespace"
permissions = "read, exec, restart"
role = "vibegrant-operate"
namespaces = ["shop"]
max_ttl = "2h"
approvers = ["alice", "bob"]
quorum = 2
"#;

pub(crate) async fn setup() -> (Shared, Shared0) {
    setup_with(|_| {}).await
}

/// `setup` with settings that differ from the reviewer's (rate limits are off there).
pub(crate) async fn setup_with(change: impl FnOnce(&mut Settings)) -> (Shared, Shared0) {
    let mock: Shared0 = Arc::default();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    let app = Router::new().fallback(bao).with_state(mock.clone());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });

    let file = std::env::temp_dir().join(format!("vibegrant-sec-{}-{}.toml", std::process::id(), random_token(6)));
    std::fs::write(&file, CATALOGUE).unwrap();
    let mut settings = Settings {
        public_url: "https://grant.example.org".parse().unwrap(),
        listen: "127.0.0.1:0".into(),
        app_listen: None,
        tls: Tls::Off,
        acme_production: false,
        bao_addr: format!("http://{addr}"),
        bao_cacert: None,
        bao_auth_role: "vibegrant".into(),
        bao_token: Some("test".into()),
        bao_kv_mount: "kv".into(),
        bao_kv_prefix: "vibegrant".into(),
        bao_engine_reset: false,
        kube_api: "https://kubernetes.invalid".into(),
        kube_ca: "/nonexistent".into(),
        sa_token: "/nonexistent".into(),
        grant_namespace: "vibegrant".into(),
        entitlements: file.clone(),
        push_contact: "mailto:ops@example.org".into(),
        push_hosts: crate::config::push_hosts(crate::config::PUSH_HOSTS).unwrap(),
        rate_link: 0,
        rate_signin: 0,
        trusted_proxies: vec![],
        client_addr_header: None,
        max_connections: 1024,
        max_connections_per_source: 256,
        metrics_listen: None,
    };
    change(&mut settings);
    let s = State::new(settings).await.unwrap();
    let _ = std::fs::remove_file(file);
    (s, mock)
}

pub(crate) fn agent_pem() -> String {
    static PEM: OnceLock<String> = OnceLock::new();
    PEM.get_or_init(|| {
        let k = openssl::pkey::PKey::from_rsa(openssl::rsa::Rsa::generate(3072).unwrap()).unwrap();
        String::from_utf8(k.public_key_to_pem().unwrap()).unwrap()
    })
    .clone()
}

pub(crate) fn ask(entitlement: &str, namespace: &str, ttl: Duration) -> Ask {
    Ask {
        entitlement: entitlement.into(),
        namespace: namespace.into(),
        ttl,
        reason: "look at the deployment".into(),
        public_key_pem: agent_pem(),
    }
}

pub(crate) async fn serve_agent_api(s: &Shared) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    let app = crate::api::routes().with_state(s.clone());
    tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    format!("http://{addr}")
}

pub(crate) fn stored(mock: &Shared0, key: &str) -> Value {
    mock.lock().unwrap().kv[key].last().unwrap()["v"].clone()
}

/// F-01. The request ID in the poll path must be treated as an opaque ID: it must never select another KV
/// entry, and what OpenBao holds must never come back in an error.
#[tokio::test]
async fn poll_neither_reaches_nor_reveals_other_kv_entries() {
    let (s, mock) = setup().await;
    let vapid = stored(&mock, "state/vapid").as_str().unwrap().to_owned();
    s.bao.put("acme/cert-0123", &"TLS-PRIVATE-KEY-MARKER").await.unwrap();
    let base = serve_agent_api(&s).await;
    let http = reqwest::Client::new();

    for (id, secret) in [
        ("..%2Fstate%2Fvapid", vapid.as_str()),
        ("..%2Facme%2Fcert-0123", "TLS-PRIVATE-KEY-MARKER"),
    ] {
        // No link exists at all: this caller holds nothing.
        let resp = http
            .get(format!("{base}/l/no-such-link/requests/{id}"))
            .send()
            .await
            .unwrap();
        let status = resp.status();
        let body = resp.text().await.unwrap();
        assert!(
            !body.contains(secret),
            "the answer to a caller without a link contains a stored secret"
        );
        assert_eq!(status, 404, "without a valid link nothing answers");
    }
}

/// F-02. A recorded approval is for one decision; an older KV version of the record must not be usable to
/// count it again after the grant was revoked.
#[tokio::test]
async fn an_older_version_of_a_request_cannot_be_approved_again() {
    let (s, mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["operate".into()], 1, Duration::from_secs(900))
        .await
        .unwrap();
    let r = s
        .create_request(&secret, ask("operate", "shop", Duration::from_secs(3600)))
        .await
        .unwrap();
    let grant = r.grant.clone();

    assert_eq!(
        s.approve(&r.id, "bob", grant.clone()).await.unwrap().status,
        Status::Pending
    ); // version 2
    assert_eq!(
        s.approve(&r.id, "alice", grant.clone()).await.unwrap().status,
        Status::Approved
    ); // version 3
    s.revoke(&r.id, "bob").await.unwrap(); // version 4: bob withdraws the grant
    assert_eq!(mock.lock().unwrap().mints.len(), 1);

    // alice alone, naming the version that still holds bob's approval.
    let again = s.approve(&format!("{}?version=2", r.id), "alice", grant).await;
    assert!(
        again.is_err(),
        "a revoked two-person grant was approved again by one person"
    );
    assert_eq!(mock.lock().unwrap().mints.len(), 1, "a second credential was minted");
    assert_eq!(stored(&mock, &format!("requests/{}", r.id))["status"], "revoked");
}

/// F-02. One-time delivery must hold for whatever spelling of the ID the caller uses.
#[tokio::test]
async fn the_kubeconfig_is_delivered_once() {
    let (s, _mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["read".into()], 1, Duration::from_secs(900))
        .await
        .unwrap();
    let r = s
        .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
        .await
        .unwrap();
    s.approve(&r.id, "alice", r.grant.clone()).await.unwrap(); // version 2 holds the sealed kubeconfig
    let first = s.take_sealed(&secret, &r.id).await.unwrap().unwrap();
    assert!(first.1.is_some());
    let second = s.take_sealed(&secret, &format!("{}?version=2", r.id)).await;
    let delivered_again = matches!(second, Ok(Some((_, Some(_)))));
    assert!(!delivered_again, "the sealed kubeconfig was handed out a second time");
}

/// F-03. Whoever approves a narrowed grant approves that grant; a later approval prepared for the wider one
/// must not put the wider one back.
#[tokio::test]
async fn a_later_approval_cannot_widen_what_an_earlier_approver_narrowed() {
    let (s, mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["operate".into()], 1, Duration::from_secs(900))
        .await
        .unwrap();
    let r = s
        .create_request(&secret, ask("operate", "shop", Duration::from_secs(7200)))
        .await
        .unwrap();

    // bob's passkey step was started while the request still said two hours.
    let bobs = s.narrowed(&r, None, None).unwrap();
    // alice approves thirty minutes and finishes first.
    let alices = s.narrowed(&r, Some(Duration::from_secs(1800)), None).unwrap();
    s.approve(&r.id, "alice", alices).await.unwrap();
    // bob finishes his older ceremony.
    let out = s.approve(&r.id, "bob", bobs).await;

    let minted_ttl = mock
        .lock()
        .unwrap()
        .mints
        .first()
        .map(|m| m["ttl"].as_str().unwrap().to_owned());
    assert!(
        out.is_err() || minted_ttl.as_deref() == Some("1800s"),
        "alice approved 30 minutes; minted with ttl {minted_ttl:?}"
    );
}

/// F-04. docs/design.md §7: revoking a link refuses its pending requests.
#[tokio::test]
async fn revoking_a_link_refuses_its_pending_requests() {
    let (s, mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["read".into()], 2, Duration::from_secs(900))
        .await
        .unwrap();
    let r = s
        .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
        .await
        .unwrap();
    s.revoke_link(&r.link, "alice").await.unwrap();
    let out = s.approve(&r.id, "alice", r.grant.clone()).await;
    assert!(out.is_err(), "a request made through a revoked link was approved");
    assert!(
        mock.lock().unwrap().mints.is_empty(),
        "and a credential was minted for it"
    );
}

/// F-12. The sweep must not overwrite a record that changed after the sweep read it.
#[tokio::test]
async fn the_sweep_does_not_overwrite_an_approval_made_meanwhile() {
    let (s, mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["read".into()], 2, Duration::from_secs(900))
        .await
        .unwrap();
    let a = s
        .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
        .await
        .unwrap();
    let b = s
        .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
        .await
        .unwrap();
    // Both have waited just over an hour; `a` is the newer one, so the sweep handles it first.
    for (r, age) in [(&a, 3700), (&b, 3800)] {
        let mut old = r.clone();
        old.created = now() - age;
        s.bao.put(&format!("requests/{}", r.id), &old).await.unwrap();
    }
    mock.lock().unwrap().slow_put_of = Some(format!("requests/{}", a.id));

    let sweeper = s.clone();
    let sweep = tokio::spawn(async move { sweeper.sweep().await });
    tokio::time::sleep(Duration::from_millis(150)).await; // the sweep has read both and is writing `a`
    let approved = s.approve(&b.id, "alice", b.grant.clone()).await;
    sweep.await.unwrap().unwrap();

    let rec = stored(&mock, &format!("requests/{}", b.id));
    let minted = !mock.lock().unwrap().mints.is_empty();
    assert!(approved.is_ok() == minted);
    assert!(
        !minted || rec["lease_id"].is_string(),
        "a credential was minted, but the stored record is {} without a lease ID: it cannot be revoked",
        rec["status"]
    );
}

/// F-13. If the write after minting fails, the lease must not be left behind unrecorded.
#[tokio::test]
async fn a_failed_write_after_minting_does_not_orphan_the_lease() {
    let (s, mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["read".into()], 1, Duration::from_secs(900))
        .await
        .unwrap();
    let r = s
        .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
        .await
        .unwrap();
    mock.lock().unwrap().fail_put_of = Some(format!("requests/{}", r.id));
    let out = s.approve(&r.id, "alice", r.grant.clone()).await;
    assert!(out.is_err());
    {
        // In a block rather than with `drop`: clippy does not see a `drop` before the await below.
        let g = mock.lock().unwrap();
        assert_eq!(g.mints.len(), 1);
        assert_eq!(g.revoked.len(), 1, "the minted lease was neither recorded nor revoked");
    }
    assert!(
        s.live.lock().await.get(&r.id).is_none(),
        "the proxy still accepts the unrecorded token"
    );
}

/// F-06. Revocation must cut the proxy first, whatever OpenBao does.
#[tokio::test]
async fn revoking_cuts_the_proxy_even_when_openbao_is_down() {
    let (s, mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["read".into()], 1, Duration::from_secs(900))
        .await
        .unwrap();
    let r = s
        .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
        .await
        .unwrap();
    s.approve(&r.id, "alice", r.grant.clone()).await.unwrap();
    assert!(s.authorize(&r.id, "tok-1").await.is_some());
    mock.lock().unwrap().down = true;
    let _ = s.revoke(&r.id, "alice").await;
    assert!(
        s.authorize(&r.id, "tok-1").await.is_none(),
        "the proxy still serves a grant its approver revoked"
    );
}

/// F-06. A revocation that failed at OpenBao must stay in force at the proxy across a restart.
#[tokio::test]
async fn a_failed_revocation_stays_blocked_after_a_restart() {
    let (s, mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["read".into()], 1, Duration::from_secs(900))
        .await
        .unwrap();
    let r = s
        .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
        .await
        .unwrap();
    s.approve(&r.id, "alice", r.grant.clone()).await.unwrap();
    mock.lock().unwrap().fail_revoke = true;
    assert!(s.revoke(&r.id, "alice").await.is_err());
    assert!(s.authorize(&r.id, "tok-1").await.is_none());
    s.reload_live().await.unwrap(); // what a restart does
    assert!(
        s.authorize(&r.id, "tok-1").await.is_none(),
        "after a restart the proxy serves the grant again"
    );
}

/// F-14. A wrong enrolment code is refused, whatever its length.
#[tokio::test]
async fn a_wrong_length_enrolment_code_is_refused_without_a_panic() {
    let (s, _mock) = setup().await;
    let e = Enrolment {
        code: "0123456789abcdef".into(),
        expires: now() + 3600,
    };
    s.bao.put("enrol/alice", &e).await.unwrap();
    assert!(!s.take_enrolment("alice", "short").await.unwrap());
}

/// F-15. A TTL that rounds to zero seconds must be refused, both when asked and when narrowed.
#[tokio::test]
async fn a_sub_second_ttl_is_refused() {
    let (s, _mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["read".into()], 2, Duration::from_secs(900))
        .await
        .unwrap();
    let link = s.link_by_secret(&secret).await.unwrap().unwrap();
    assert!(
        s.check_ask(&link, &ask("read", "", Duration::from_millis(500)))
            .is_err(),
        "asked 500ms, accepted"
    );
    let r = s
        .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
        .await
        .unwrap();
    assert!(
        s.narrowed(&r, Some(Duration::from_millis(500)), None).is_err(),
        "narrowed to 500ms, accepted"
    );
}

/// F-16. Closing a link is for those who may grant what it offers.
#[tokio::test]
async fn only_those_who_may_grant_a_link_may_close_it() {
    let (s, mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["read".into()], 1, Duration::from_secs(900))
        .await
        .unwrap();
    let id = sha256_hex(secret.as_bytes());
    let out = s.revoke_link(&id, "carol").await; // carol approves nothing
    assert!(out.is_err(), "carol closed alice's link");
    assert_eq!(stored(&mock, &format!("links/{id}"))["revoked"], false);
}

/// F-02. Deciding must act on the current record only; a live grant must stay revocable.
#[tokio::test]
async fn an_older_version_cannot_be_denied_over_a_live_grant() {
    let (s, mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["read".into()], 1, Duration::from_secs(900))
        .await
        .unwrap();
    let r = s
        .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
        .await
        .unwrap();
    s.approve(&r.id, "alice", r.grant.clone()).await.unwrap(); // version 2: approved, credential live
    let out = s.deny(&format!("{}?version=1", r.id), "alice").await;
    assert!(out.is_err(), "a live grant was turned into a denied record");
    assert_eq!(stored(&mock, &format!("requests/{}", r.id))["status"], "approved");
    assert!(s.authorize(&r.id, "tok-1").await.is_some());
    s.revoke(&r.id, "alice").await.expect("a live grant can be revoked");
}
