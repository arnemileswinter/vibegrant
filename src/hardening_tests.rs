//! Tests of the security fixes that the reviewer's regression tests (`security_regressions.rs`) do not
//! cover. Same stand-in for OpenBao; the HTTP routes are served in-process.

use std::{sync::Arc, time::Duration};

use axum::middleware;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use openssl::{
    bn::BigNumContext,
    ec::{EcGroup, EcKey},
    hash::MessageDigest,
    nid::Nid,
    pkey::{PKey, Private},
    sign::{Signer, Verifier},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::{
    app, guard,
    model::{Enrolment, PersonState, PushSubscription, Status, now},
    state::{Refusal, RevocationPending, Shared, security_regressions::*},
};

const ORIGIN: &str = "https://grant.example.org";
const RP_ID: &str = "grant.example.org";
const CODE: &str = "0123456789abcdef";

#[path = "hardening_more.rs"]
mod more;

/// The app as `main` serves it: its routes behind the header layer.
async fn serve_app(s: &Shared) -> String {
    serve_app_with_sessions(s).await.0
}

async fn serve_app_with_sessions(s: &Shared) -> (String, Arc<app::Sessions>) {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    let sessions = Arc::new(app::Sessions::default());
    let router = app::routes(s.clone(), sessions.clone()).layer(middleware::from_fn_with_state(true, guard::headers));
    tokio::spawn(async move { axum::serve(l, router).await.unwrap() });
    (format!("http://{addr}"), sessions)
}

/// A passkey for tests: a P-256 key that answers WebAuthn ceremonies as a phone's authenticator does, with
/// user verification. It lets the tests go through the real routes, passkey checks included.
struct Authenticator {
    key: PKey<Private>,
    id: Vec<u8>,
    counter: u32,
}

impl Authenticator {
    fn new() -> Self {
        let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
        let mut id = vec![0u8; 16];
        openssl::rand::rand_bytes(&mut id).unwrap();
        Self {
            key: PKey::from_ec_key(EcKey::generate(&group).unwrap()).unwrap(),
            id,
            counter: 0,
        }
    }

    fn client_data(kind: &str, challenge: &Value) -> Vec<u8> {
        json!({ "type": kind, "challenge": challenge, "origin": ORIGIN, "crossOrigin": false })
            .to_string()
            .into_bytes()
    }

    /// `rpIdHash || flags || counter`; flags: user present, user verified, and `0x40` with credential data.
    fn auth_data(&self, flags: u8) -> Vec<u8> {
        let mut d = Sha256::digest(RP_ID.as_bytes()).to_vec();
        d.push(flags);
        d.extend_from_slice(&self.counter.to_be_bytes());
        d
    }

    /// The answer to `navigator.credentials.create`: attestation "none", the public key in COSE form.
    fn register(&self, options: &Value) -> Value {
        let ec = self.key.ec_key().unwrap();
        let (mut x, mut y) = (openssl::bn::BigNum::new().unwrap(), openssl::bn::BigNum::new().unwrap());
        ec.public_key()
            .affine_coordinates_gfp(ec.group(), &mut x, &mut y, &mut BigNumContext::new().unwrap())
            .unwrap();
        let mut auth = self.auth_data(0x45);
        auth.extend_from_slice(&[0u8; 16]); // AAGUID
        auth.extend_from_slice(&(self.id.len() as u16).to_be_bytes());
        auth.extend_from_slice(&self.id);
        // CBOR: {1: 2 (EC2), 3: -7 (ES256), -1: 1 (P-256), -2: x, -3: y}
        auth.extend_from_slice(&[0xa5, 0x01, 0x02, 0x03, 0x26, 0x20, 0x01, 0x21, 0x58, 0x20]);
        auth.extend_from_slice(&x.to_vec_padded(32).unwrap());
        auth.extend_from_slice(&[0x22, 0x58, 0x20]);
        auth.extend_from_slice(&y.to_vec_padded(32).unwrap());
        // CBOR: {"fmt": "none", "attStmt": {}, "authData": <bytes>}
        let mut att = vec![0xa3, 0x63];
        att.extend_from_slice(b"fmt");
        att.push(0x64);
        att.extend_from_slice(b"none");
        att.push(0x67);
        att.extend_from_slice(b"attStmt");
        att.push(0xa0);
        att.push(0x68);
        att.extend_from_slice(b"authData");
        att.extend_from_slice(&[0x58, auth.len() as u8]);
        att.extend_from_slice(&auth);
        let cdj = Self::client_data("webauthn.create", &options["publicKey"]["challenge"]);
        json!({
            "id": B64.encode(&self.id), "rawId": B64.encode(&self.id), "type": "public-key", "extensions": {},
            "response": { "attestationObject": B64.encode(att), "clientDataJSON": B64.encode(cdj) },
        })
    }

    /// The answer to `navigator.credentials.get`.
    fn assert(&mut self, options: &Value) -> Value {
        self.counter += 1;
        let auth = self.auth_data(0x05);
        let cdj = Self::client_data("webauthn.get", &options["publicKey"]["challenge"]);
        let mut signer = Signer::new(MessageDigest::sha256(), &self.key).unwrap();
        signer.update(&auth).unwrap();
        signer.update(&Sha256::digest(&cdj)).unwrap();
        json!({
            "id": B64.encode(&self.id), "rawId": B64.encode(&self.id), "type": "public-key", "extensions": {},
            "response": {
                "authenticatorData": B64.encode(auth), "clientDataJSON": B64.encode(cdj),
                "signature": B64.encode(signer.sign_to_vec().unwrap()), "userHandle": null,
            },
        })
    }
}

fn cookie(resp: &reqwest::Response) -> String {
    let set = resp.headers()["set-cookie"].to_str().unwrap();
    set.split(';').next().unwrap().to_owned()
}

/// A call as the app's page makes it: its origin, the session cookie, a JSON body where there is one.
async fn call(base: &str, method: &str, path: &str, session: &str, body: Option<Value>) -> reqwest::Response {
    let mut req = reqwest::Client::new()
        .request(method.parse().unwrap(), format!("{base}{path}"))
        .header("Origin", ORIGIN)
        .header("Cookie", session);
    if let Some(b) = body {
        req = req.json(&b);
    }
    req.send().await.unwrap()
}

async fn write_code(s: &Shared, person: &str, code: &str) {
    let e = Enrolment {
        code: code.into(),
        expires: now() + 3600,
    };
    s.bao.put(&format!("enrol/{person}"), &e).await.unwrap();
}

/// Enrols a passkey through the routes; returns the session cookie.
async fn enrol(s: &Shared, base: &str, person: &str, auth: &Authenticator) -> String {
    write_code(s, person, CODE).await;
    let start = post(base, "/app/api/enrol/start", json!({ "person": person, "code": CODE })).await;
    assert_eq!(start.status(), 200);
    let start: Value = start.json().await.unwrap();
    let credential = auth.register(&start["options"]);
    let fin = post(
        base,
        "/app/api/enrol/finish",
        json!({ "ceremony": start["ceremony"], "credential": credential }),
    )
    .await;
    assert_eq!(fin.status(), 200, "{}", fin.text().await.unwrap());
    cookie(&fin)
}

/// A link and one pending request through it, made as an approver and an agent would.
async fn pending_request(s: &Shared, entitlement: &str, namespace: &str) -> crate::model::Request {
    let secret = s
        .create_link("alice", vec![entitlement.into()], 5, Duration::from_secs(900))
        .await
        .unwrap();
    s.create_request(&secret, ask(entitlement, namespace, Duration::from_secs(3600)))
        .await
        .unwrap()
}

async fn post(base: &str, path: &str, body: Value) -> reqwest::Response {
    reqwest::Client::new()
        .post(format!("{base}{path}"))
        .header("Origin", ORIGIN)
        .json(&body)
        .send()
        .await
        .unwrap()
}

/// Nothing in an answer may name OpenBao's address, its paths or its own error text.
fn assert_no_internals(body: &str) {
    for needle in ["127.0.0.1", "/v1/", "kv/", "vibegrant/", "sealed", "OpenBao", "errors"] {
        assert!(!body.contains(needle), "the answer contains {needle:?}: {body}");
    }
}

/// F-17. While OpenBao is down the link API answers with a fixed text.
#[tokio::test]
async fn the_link_api_does_not_pass_on_internal_errors() {
    let (s, mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["read".into()], 1, std::time::Duration::from_secs(900))
        .await
        .unwrap();
    let base = serve_agent_api(&s).await;
    mock.lock().unwrap().down = true;
    let http = reqwest::Client::new();
    for path in [format!("/l/{secret}"), format!("/l/{secret}/requests/aaaaaaaaaaaaaaaa")] {
        let resp = http.get(format!("{base}{path}")).send().await.unwrap();
        assert_eq!(resp.status(), 503);
        let body = resp.text().await.unwrap();
        assert_no_internals(&body);
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(v["detail"], "temporarily unavailable");
    }
    // A secret or an ID of the wrong shape is no link at all, and OpenBao is not even asked.
    for path in [
        "/l/short",
        "/l/..%2Fstate%2Fvapid",
        &format!("/l/{secret}/requests/short"),
    ] {
        assert_eq!(http.get(format!("{base}{path}")).send().await.unwrap().status(), 404);
    }
}

/// F-17. The app API answers an internal failure with a fixed text, a code and a reference.
#[tokio::test]
async fn the_app_api_does_not_pass_on_internal_errors() {
    let (s, mock) = setup().await;
    let base = serve_app(&s).await;
    mock.lock().unwrap().down = true;
    let resp = post(&base, "/app/api/login/start", json!({ "person": "alice" })).await;
    assert_eq!(resp.status(), 503);
    let body = resp.text().await.unwrap();
    assert_no_internals(&body);
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["error"], "temporarily unavailable");
    assert_eq!(v["code"], "storage_unavailable");
    assert!(v["ref"].is_string());
}

/// Approves `id` through the routes, passkey check included; returns the answer of the last step.
async fn approve_by_passkey(base: &str, session: &str, phone: &mut Authenticator, id: &str) -> reqwest::Response {
    let path = format!("/app/api/requests/{id}/approve");
    let start: Value = call(base, "POST", &path, session, Some(json!({})))
        .await
        .json()
        .await
        .unwrap();
    call(
        base,
        "POST",
        "/app/api/act/finish",
        session,
        Some(json!({ "ceremony": start["ceremony"], "credential": phone.assert(&start["options"]) })),
    )
    .await
}

async fn minting(base: &str, session: &str) -> Value {
    let resp = call(base, "GET", "/app/api/health", session, None).await;
    assert_eq!(resp.status(), 200);
    resp.json::<Value>().await.unwrap()["minting"].clone()
}

/// What OpenBao 2.7.4 answers a mint with when the cluster refuses the credential of its Kubernetes engine.
const REFUSED_CREDENTIAL: &str = r#"{"errors":["1 error occurred:\n\t* failed to create RoleBinding/ClusterRoleBinding 'x' for y: Unauthorized\n\n"]}"#;
/// And when the role does not allow the namespace.
const REFUSED_NAMESPACE: &str = r#"{"errors":["kubernetes_namespace 'x' is not present in role's allowed_kubernetes_namespaces or does not match role's label selector allowed_kubernetes_namespace_selector"]}"#;

/// OpenBao answers, but its Kubernetes engine cannot create the access: the app is told exactly that, with
/// a reference and nothing of OpenBao's text, and not that the storage is down. Nothing is approved, and
/// that the engine's credential was refused is remembered until a mint succeeds.
#[tokio::test]
async fn a_mint_that_openbao_cannot_do_is_not_reported_as_storage_being_down() {
    let (s, mock) = setup().await;
    let base = serve_app(&s).await;
    let mut phone = Authenticator::new();
    let session = enrol(&s, &base, "alice", &phone).await;
    let r = pending_request(&s, "read", "").await;
    assert!(minting(&base, &session).await.is_null());
    assert_eq!(call(&base, "GET", "/app/api/health", "", None).await.status(), 401);

    mock.lock().unwrap().fail_mint = Some((500, REFUSED_CREDENTIAL.into()));
    let before = now();
    let fin = approve_by_passkey(&base, &session, &mut phone, &r.id).await;
    assert_eq!(fin.status(), 500);
    let body = fin.text().await.unwrap();
    assert_no_internals(&body);
    assert!(!body.contains("Unauthorized"), "{body}");
    let v: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["code"], "mint_failed");
    assert_eq!(v["error"], "the access could not be created");
    assert!(v["ref"].as_str().is_some_and(|r| !r.is_empty()));
    let rec = stored(&mock, &format!("requests/{}", r.id));
    assert_eq!(rec["status"], "pending");
    assert_eq!(rec["approvals"], json!([]), "an approval was stored without its access");
    assert!(mock.lock().unwrap().revoked.is_empty());
    assert_eq!(
        mock.lock().unwrap().resets,
        0,
        "without the setting, kubernetes/config is not written"
    );
    assert!(s.authorize(&r.id, "tok-1").await.is_none());
    let health = minting(&base, &session).await;
    let since = health["failing_since"].as_u64().expect("the fault is not remembered");
    assert!(since >= before && since <= now());
    assert!(health["last_failed"].as_u64().is_some_and(|last| last >= since));
    assert_no_internals(&health.to_string());

    // A refusal that concerns this one request says nothing about the next: it does not replace the fault.
    mock.lock().unwrap().fail_mint = Some((400, REFUSED_NAMESPACE.into()));
    let fin = approve_by_passkey(&base, &session, &mut phone, &r.id).await;
    assert_eq!(fin.status(), 500);
    assert_eq!(fin.json::<Value>().await.unwrap()["code"], "mint_failed");
    assert_eq!(minting(&base, &session).await["failing_since"], since);

    // OpenBao itself unavailable is still that.
    mock.lock().unwrap().fail_mint = Some((503, r#"{"errors":["Vault is sealed"]}"#.into()));
    let fin = approve_by_passkey(&base, &session, &mut phone, &r.id).await;
    assert_eq!(fin.status(), 503);
    assert_eq!(fin.json::<Value>().await.unwrap()["code"], "storage_unavailable");

    mock.lock().unwrap().fail_mint = None;
    let fin = approve_by_passkey(&base, &session, &mut phone, &r.id).await;
    assert_eq!(fin.status(), 200, "{}", fin.text().await.unwrap());
    assert_eq!(fin.json::<Value>().await.unwrap()["status"], "approved");
    assert!(
        minting(&base, &session).await.is_null(),
        "a mint succeeded, the fault is over"
    );
}

/// A failed mint that may concern the one request alone says nothing about the next: it is answered, and
/// not remembered. Neither is a wrong path, which is not "storage down" either.
#[tokio::test]
async fn only_a_refused_credential_is_remembered_as_a_fault_of_the_engine() {
    let (s, mock) = setup().await;
    let r = pending_request(&s, "read", "").await;
    for (status, text) in [
        (400, REFUSED_NAMESPACE),
        // The engine passes on whatever the cluster answers, such as a namespace that does not exist.
        (
            500,
            r#"{"errors":["1 error occurred:\n\t* namespaces \"x\" not found\n\n"]}"#,
        ),
        (403, r#"{"errors":["1 error occurred:\n\t* permission denied\n\n"]}"#),
        (
            404,
            r#"{"errors":["no handler for route \"kubernetes/creds/vibegrant-read\". route entry not found."]}"#,
        ),
        // An answer without a lease or a token is no mint either.
        (200, r#"{"data":{}}"#),
    ] {
        mock.lock().unwrap().fail_mint = Some((status, text.into()));
        let e = s.approve(&r.id, "alice", r.grant.clone()).await.unwrap_err();
        assert!(e.is::<crate::bao::MintFailed>(), "{status}: {e:#}");
        assert!(s.engine_refused().is_none(), "{status}");
    }
    assert_eq!(stored(&mock, &format!("requests/{}", r.id))["status"], "pending");
}

/// With `VG_BAO_ENGINE_RESET`, a refused credential of the engine is met by one write to `kubernetes/config`
/// without a value and one more try: the approval the person gave goes through.
#[tokio::test]
async fn with_the_setting_the_engine_reads_its_credential_again_and_the_mint_is_tried_once_more() {
    let (s, mock) = setup_with(|st| st.bao_engine_reset = true).await;
    let r = pending_request(&s, "read", "").await;
    mock.lock().unwrap().fail_mint = Some((500, REFUSED_CREDENTIAL.into()));
    s.approve(&r.id, "alice", r.grant.clone()).await.unwrap();
    assert_eq!(mock.lock().unwrap().resets, 1);
    assert_eq!(stored(&mock, &format!("requests/{}", r.id))["status"], "approved");
    assert!(s.engine_refused().is_none());

    // No other failure is a reason to write the engine's configuration.
    let r = pending_request(&s, "read", "").await;
    mock.lock().unwrap().fail_mint = Some((500, r#"{"errors":["namespaces \"x\" not found"]}"#.into()));
    s.approve(&r.id, "alice", r.grant.clone()).await.unwrap_err();
    assert_eq!(mock.lock().unwrap().resets, 1);
    mock.lock().unwrap().fail_mint = None;
    s.approve(&r.id, "alice", r.grant.clone()).await.unwrap();
    assert_eq!(mock.lock().unwrap().resets, 1, "a mint that works needs no reset");

    // The same for a grant that ends while the credential is refused: its lease is revoked in that sweep.
    let key = format!("requests/{}", r.id);
    let mut rec = s.request(&r.id).await.unwrap().unwrap();
    rec.expires = Some(now() - 1);
    s.bao.put(&key, &rec).await.unwrap();
    mock.lock().unwrap().fail_revoke = true;
    s.a_minute_passes_for_the_engine();
    s.sweep().await.unwrap();
    assert_eq!(mock.lock().unwrap().resets, 2);
    assert_eq!(mock.lock().unwrap().revoked, ["kubernetes/creds/vibegrant-read/2"]);
    assert!(s.engine_refused().is_none());
}

/// The setting without the line in vibegrant's policy, or a credential that a reset does not renew: the
/// answer is the one without the setting, and there is one try, not a loop.
#[tokio::test]
async fn a_reset_that_does_not_help_leaves_the_answer_as_it_was() {
    let (s, mock) = setup_with(|st| st.bao_engine_reset = true).await;
    let r = pending_request(&s, "read", "").await;
    mock.lock().unwrap().fail_mint = Some((500, REFUSED_CREDENTIAL.into()));
    mock.lock().unwrap().reset_denied = true;
    let e = s.approve(&r.id, "alice", r.grant.clone()).await.unwrap_err();
    assert_eq!(
        e.downcast_ref::<crate::bao::MintFailed>().unwrap().fault,
        crate::bao::EngineFault::Credential
    );
    assert_eq!(mock.lock().unwrap().resets, 0);
    assert!(s.engine_refused().is_some());
    assert_eq!(stored(&mock, &format!("requests/{}", r.id))["status"], "pending");
}

/// OpenBao takes the mint and does not answer in time: that is not "storage down" and not "not created"
/// either, since OpenBao may still create the access. Nothing is approved.
#[tokio::test]
async fn a_mint_that_openbao_does_not_answer_in_time_is_reported_as_that() {
    let (s, mock) = setup().await;
    let base = serve_app(&s).await;
    let mut phone = Authenticator::new();
    let session = enrol(&s, &base, "alice", &phone).await;
    let r = pending_request(&s, "read", "").await;
    mock.lock().unwrap().slow_mint = true;
    let fin = approve_by_passkey(&base, &session, &mut phone, &r.id).await;
    assert_eq!(fin.status(), 500);
    let v: Value = fin.json().await.unwrap();
    assert_eq!(v["code"], "mint_unanswered");
    assert!(v["ref"].is_string());
    assert_eq!(stored(&mock, &format!("requests/{}", r.id))["status"], "pending");
    assert!(minting(&base, &session).await.is_null());
}

/// A grant ends by its time. If OpenBao could not remove the ServiceAccount and the binding then, its lease
/// is still there: vibegrant asks until it is gone, and says meanwhile that the engine's credential was
/// refused.
#[tokio::test]
async fn a_lease_openbao_could_not_end_is_revoked_once_it_can() {
    let (s, mock) = setup().await;
    let mut ended = vec![];
    for _ in 0..2 {
        let r = pending_request(&s, "read", "").await;
        s.approve(&r.id, "alice", r.grant.clone()).await.unwrap();
        let key = format!("requests/{}", r.id);
        let mut rec = s.request(&r.id).await.unwrap().unwrap();
        rec.expires = Some(now() - 1);
        s.bao.put(&key, &rec).await.unwrap();
        ended.push(key);
    }
    let other = pending_request(&s, "read", "").await;
    s.approve(&other.id, "alice", other.grant.clone()).await.unwrap();

    mock.lock().unwrap().fail_revoke = true;
    s.sweep().await.unwrap();
    for key in &ended {
        assert_eq!(
            stored(&mock, key)["status"],
            "expired",
            "the grant ends whatever OpenBao does"
        );
    }
    assert!(mock.lock().unwrap().revoked.is_empty());
    let (first, _) = s.engine_refused().expect("the refused credential is not remembered");
    s.sweep().await.unwrap();
    assert_eq!(
        s.engine_refused().map(|(f, _)| f),
        Some(first),
        "still refused, since the same time"
    );

    // A lease that was not stuck says nothing about the engine: one that is gone answers with success too.
    mock.lock().unwrap().fail_revoke = false;
    s.revoke(&other.id, "alice").await.unwrap();
    assert_eq!(mock.lock().unwrap().revoked, ["kubernetes/creds/vibegrant-read/3"]);
    assert!(s.engine_refused().is_some());
    mock.lock().unwrap().revoked.clear();

    s.sweep().await.unwrap();
    let mut revoked = mock.lock().unwrap().revoked.clone();
    revoked.sort();
    assert_eq!(
        revoked,
        ["kubernetes/creds/vibegrant-read/1", "kubernetes/creds/vibegrant-read/2"]
    );
    assert!(s.engine_refused().is_none());
    // Done: the leases are not asked about again.
    s.sweep().await.unwrap();
    assert_eq!(mock.lock().unwrap().revoked.len(), 2);
}

/// F-17. The first sign-in step answers alike for a person without a passkey and for a name nobody has,
/// and the same name gets the same credential IDs every time.
#[tokio::test]
async fn sign_in_start_does_not_tell_who_is_enrolled() {
    let (s, mock) = setup().await;
    let base = serve_app(&s).await;
    let before = mock.lock().unwrap().kv.len();
    let mut seen = vec![];
    for person in ["alice", "nobody", "../state/vapid", "nobody"] {
        let resp = post(&base, "/app/api/login/start", json!({ "person": person })).await;
        assert_eq!(resp.status(), 200, "{person}");
        let v: Value = resp.json().await.unwrap();
        assert_eq!(v["ceremony"].as_str().unwrap().len(), 22);
        let pk = &v["options"]["publicKey"];
        let keys: Vec<&String> = pk.as_object().unwrap().keys().collect();
        assert_eq!(
            keys,
            ["allowCredentials", "challenge", "rpId", "timeout", "userVerification"]
        );
        let creds = pk["allowCredentials"].as_array().unwrap();
        assert!(!creds.is_empty(), "{person}: an empty list would give the name away");
        assert!(creds.iter().all(|c| c["type"] == "public-key" && c["id"].is_string()));
        seen.push(creds.clone());
        // Such a ceremony cannot be finished.
        let fin = post(
            &base,
            "/app/api/login/finish",
            json!({ "ceremony": v["ceremony"], "credential": {
                "id": "AA", "rawId": "AA", "type": "public-key", "extensions": {},
                "response": { "authenticatorData": "AA", "clientDataJSON": "AA", "signature": "AA", "userHandle": null },
            }}),
        )
        .await;
        assert_eq!(fin.status(), 400);
        assert_eq!(fin.json::<Value>().await.unwrap()["code"], "ceremony_expired");
    }
    assert_eq!(seen[1], seen[3], "the same name must get the same decoy");
    assert_ne!(seen[0], seen[1]);
    assert_eq!(
        mock.lock().unwrap().kv.len(),
        before,
        "a sign-in start wrote to storage"
    );
}

/// F-18. State-changing app routes need the app's own origin; all answers carry the hardening headers.
#[tokio::test]
async fn app_routes_need_the_app_origin_and_carry_the_headers() {
    let (s, _mock) = setup().await;
    let base = serve_app(&s).await;
    let http = reqwest::Client::new();
    let logout = || http.post(format!("{base}/app/api/logout"));

    let resp = logout().send().await.unwrap();
    assert_eq!(resp.status(), 403, "a POST without Origin was accepted");
    assert_eq!(resp.json::<Value>().await.unwrap()["code"], "bad_origin");
    for origin in [
        "https://evil.grant.example.org",
        "https://grant.example.org.evil.example",
        "null",
    ] {
        assert_eq!(
            logout().header("Origin", origin).send().await.unwrap().status(),
            403,
            "{origin}"
        );
    }
    let cross = logout().header("Sec-Fetch-Site", "same-site").send().await.unwrap();
    assert_eq!(cross.status(), 403);
    assert_eq!(logout().header("Origin", ORIGIN).send().await.unwrap().status(), 204);
    let same = logout().header("Sec-Fetch-Site", "same-origin").send().await.unwrap();
    assert_eq!(same.status(), 204);

    // Reading needs no Origin (browsers send none with a same-origin GET), only a session.
    let me = http.get(format!("{base}/app/api/me")).send().await.unwrap();
    assert_eq!(me.status(), 401);
    let h = me.headers().clone();
    assert_eq!(h["x-content-type-options"], "nosniff");
    assert_eq!(h["referrer-policy"], "no-referrer");
    assert_eq!(h["cache-control"], "no-store");
    assert!(h["strict-transport-security"].to_str().unwrap().starts_with("max-age="));
    assert_eq!(me.json::<Value>().await.unwrap()["code"], "not_signed_in");

    let page = http.get(format!("{base}/app/")).send().await.unwrap();
    let csp = page.headers()["content-security-policy"].to_str().unwrap().to_owned();
    assert!(csp.contains("form-action 'none'") && csp.contains("object-src 'none'"));
    assert_eq!(page.headers()["x-content-type-options"], "nosniff");
}

/// A body that is not what a route expects gets the app's error shape, not the framework's text.
#[tokio::test]
async fn a_bad_body_is_answered_in_the_apps_error_shape() {
    let (s, _mock) = setup().await;
    let base = serve_app(&s).await;
    let resp = post(&base, "/app/api/login/start", json!({ "who": 1 })).await;
    assert_eq!(resp.status(), 400);
    assert_eq!(resp.json::<Value>().await.unwrap()["code"], "invalid_input");
    // A form post, as a cross-site page could send it, is not JSON and is refused.
    let form = reqwest::Client::new()
        .post(format!("{base}/app/api/login/start"))
        .header("Origin", ORIGIN)
        .form(&[("person", "alice")])
        .send()
        .await
        .unwrap();
    assert_eq!(form.status(), 400);
}

/// The whole way through the routes with a passkey: enrol, sign in, create a link, approve. F-10: the
/// approval is stored with the assertion that was verified, and an auditor can check it with the passkey's
/// public key alone. F-19: the passkey's counter is written with every use.
#[tokio::test]
async fn an_approval_is_stored_with_its_passkey_evidence() {
    let (s, mock) = setup().await;
    let base = serve_app(&s).await;
    let mut phone = Authenticator::new();
    let first = enrol(&s, &base, "alice", &phone).await;
    assert_eq!(call(&base, "GET", "/app/api/me", &first, None).await.status(), 200);

    // Sign in again with the passkey.
    let start: Value = post(&base, "/app/api/login/start", json!({ "person": "alice" }))
        .await
        .json()
        .await
        .unwrap();
    let ids = start["options"]["publicKey"]["allowCredentials"].as_array().unwrap();
    assert_eq!(ids.len(), 1);
    assert_eq!(
        ids[0]["id"],
        B64.encode(&phone.id),
        "an enrolled person gets the real credential ID"
    );
    let fin = post(
        &base,
        "/app/api/login/finish",
        json!({ "ceremony": start["ceremony"], "credential": phone.assert(&start["options"]) }),
    )
    .await;
    assert_eq!(fin.status(), 200, "{}", fin.text().await.unwrap());
    let session = cookie(&fin);

    // A link, by passkey step-up.
    let start: Value = call(
        &base,
        "POST",
        "/app/api/links",
        &session,
        Some(json!({ "entitlements": ["read"] })),
    )
    .await
    .json()
    .await
    .unwrap();
    let fin: Value = call(
        &base,
        "POST",
        "/app/api/act/finish",
        &session,
        Some(json!({ "ceremony": start["ceremony"], "credential": phone.assert(&start["options"]) })),
    )
    .await
    .json()
    .await
    .unwrap();
    let secret = fin["url"].as_str().unwrap().rsplit('/').next().unwrap().to_owned();
    let r = s
        .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
        .await
        .unwrap();

    // The approval.
    let path = format!("/app/api/requests/{}/approve", r.id);
    let start: Value = call(&base, "POST", &path, &session, Some(json!({ "ttl": "30m" })))
        .await
        .json()
        .await
        .unwrap();
    let assertion = phone.assert(&start["options"]);
    let fin = call(
        &base,
        "POST",
        "/app/api/act/finish",
        &session,
        Some(json!({ "ceremony": start["ceremony"], "credential": assertion })),
    )
    .await;
    assert_eq!(fin.status(), 200, "{}", fin.text().await.unwrap());
    assert_eq!(fin.json::<Value>().await.unwrap()["status"], "approved");
    assert_eq!(mock.lock().unwrap().mints[0]["ttl"], "1800s");

    let rec = stored(&mock, &format!("requests/{}", r.id));
    let approval = &rec["approvals"][0];
    assert_eq!(approval["person"], "alice");
    assert_eq!(approval["grant_hash"], start["summary"]["grant_hash"]);
    // The record keeps what the agent asked for beside the shorter time that was approved.
    assert_eq!(rec["grant"]["ttl_secs"], 1800);
    assert_eq!(rec["asked_ttl_secs"], 3600);
    let ev = &approval["evidence"];
    assert_eq!(ev["credential_id"], B64.encode(&phone.id));
    assert_eq!(ev["challenge"], start["options"]["publicKey"]["challenge"]);
    // What an auditor does: the client data names the challenge, and the signature over
    // `authenticatorData || SHA-256(clientDataJSON)` verifies with the enrolled public key.
    let decode = |field: &str| B64.decode(ev[field].as_str().unwrap()).unwrap();
    let (auth_data, cdj) = (decode("authenticator_data"), decode("client_data_json"));
    let client: Value = serde_json::from_slice(&cdj).unwrap();
    assert_eq!(client["challenge"], ev["challenge"]);
    assert_eq!(client["type"], "webauthn.get");
    assert_eq!(
        auth_data[32] & 0x04,
        0x04,
        "the user-verified flag is part of what was signed"
    );
    let mut v = Verifier::new(MessageDigest::sha256(), &phone.key).unwrap();
    v.update(&auth_data).unwrap();
    v.update(&Sha256::digest(&cdj)).unwrap();
    assert!(v.verify(&decode("signature")).unwrap());

    // The evidence stays in the record; the app's list does not hand it out.
    let list = call(&base, "GET", "/app/api/requests", &session, None)
        .await
        .text()
        .await
        .unwrap();
    assert!(!list.contains("evidence") && !list.contains("signature"));
    // Three assertions were made; the stored counter followed.
    assert_eq!(stored(&mock, "persons/alice")["passkeys"][0]["cred"]["counter"], 3);
}

/// F-03. A passkey step that is not finished within five minutes approves nothing.
#[tokio::test]
async fn a_ceremony_expires() {
    let (s, mock) = setup().await;
    let (base, sessions) = serve_app_with_sessions(&s).await;
    let mut phone = Authenticator::new();
    let session = enrol(&s, &base, "alice", &phone).await;
    let r = pending_request(&s, "read", "").await;
    let path = format!("/app/api/requests/{}/approve", r.id);

    let start: Value = call(&base, "POST", &path, &session, Some(json!({ "ttl": null })))
        .await
        .json()
        .await
        .unwrap();
    sessions.age_ceremonies(Duration::from_secs(301)).await;
    let fin = call(
        &base,
        "POST",
        "/app/api/act/finish",
        &session,
        Some(json!({ "ceremony": start["ceremony"], "credential": phone.assert(&start["options"]) })),
    )
    .await;
    assert_eq!(fin.status(), 400);
    assert_eq!(fin.json::<Value>().await.unwrap()["code"], "ceremony_expired");
    assert!(mock.lock().unwrap().mints.is_empty());
    assert_eq!(stored(&mock, &format!("requests/{}", r.id))["status"], "pending");

    // The sweep forgets what expired, and a fresh step works.
    let _ = call(&base, "POST", &path, &session, Some(json!({ "ttl": null }))).await;
    sessions.age_ceremonies(Duration::from_secs(301)).await;
    sessions.sweep().await;
    assert_eq!(sessions.ceremonies_in_flight().await, 0);
    let start: Value = call(&base, "POST", &path, &session, Some(json!({ "ttl": null })))
        .await
        .json()
        .await
        .unwrap();
    let fin = call(
        &base,
        "POST",
        "/app/api/act/finish",
        &session,
        Some(json!({ "ceremony": start["ceremony"], "credential": phone.assert(&start["options"]) })),
    )
    .await;
    assert_eq!(fin.status(), 200);
    // A ceremony is used up by its first finish.
    let again = call(
        &base,
        "POST",
        "/app/api/act/finish",
        &session,
        Some(json!({ "ceremony": start["ceremony"], "credential": phone.assert(&start["options"]) })),
    )
    .await;
    assert_eq!(again.status(), 400);
    assert_eq!(mock.lock().unwrap().mints.len(), 1);
}

/// F-14. An enrolment code is not spent by typing it, is spent when the passkey is stored, and then works
/// for nobody else: of two enrolments started with one code, one passkey results.
#[tokio::test]
async fn an_enrolment_code_works_once() {
    let (s, mock) = setup().await;
    let base = serve_app(&s).await;
    write_code(&s, "alice", CODE).await;
    let start = |code: &'static str| {
        post(
            &base,
            "/app/api/enrol/start",
            json!({ "person": "alice", "code": code }),
        )
    };

    // Wrong codes, of the right and of other lengths, are refused alike and cost nothing.
    for wrong in ["0123456789abcdeX", "short", ""] {
        let resp = start(wrong).await;
        assert_eq!(resp.status(), 403);
        assert_eq!(resp.json::<Value>().await.unwrap()["error"], "unknown person or code");
    }
    assert_eq!(start("anything-at-all").await.status(), 403);
    assert_eq!(
        post(
            &base,
            "/app/api/enrol/start",
            json!({ "person": "nobody", "code": CODE })
        )
        .await
        .status(),
        403
    );

    // The owner starts and cancels the passkey prompt; someone who saw the code starts as well.
    let abandoned = start(CODE).await;
    assert_eq!(abandoned.status(), 200);
    let (owner, other) = (Authenticator::new(), Authenticator::new());
    let a: Value = start(CODE).await.json().await.unwrap();
    let b: Value = start(CODE).await.json().await.unwrap();
    let finish = |v: &Value, auth: &Authenticator| {
        post(
            &base,
            "/app/api/enrol/finish",
            json!({ "ceremony": v["ceremony"], "credential": auth.register(&v["options"]) }),
        )
    };
    assert_eq!(finish(&a, &owner).await.status(), 200);
    let second = finish(&b, &other).await;
    assert_eq!(second.status(), 403, "a second passkey was enrolled with the same code");
    assert_eq!(second.json::<Value>().await.unwrap()["error"], "unknown person or code");

    let person = stored(&mock, "persons/alice");
    assert_eq!(person["passkeys"].as_array().unwrap().len(), 1);
    assert_eq!(person["passkeys"][0]["cred"]["cred_id"], B64.encode(&owner.id));
    assert!(
        !mock.lock().unwrap().kv.contains_key("enrol/alice"),
        "the spent code is still stored"
    );
    assert_eq!(start(CODE).await.status(), 403);

    // A code under 16 characters is not accepted, even when it is the stored one.
    write_code(&s, "bob", "short123").await;
    let resp = post(
        &base,
        "/app/api/enrol/start",
        json!({ "person": "bob", "code": "short123" }),
    )
    .await;
    assert_eq!(resp.status(), 403);
}

/// F-14. Of several callers that claim one code at the same time, check-and-set lets one win.
#[tokio::test]
async fn an_enrolment_code_is_claimed_by_one_caller() {
    let (s, _mock) = setup().await;
    write_code(&s, "alice", CODE).await;
    let (a, b, c) = tokio::join!(
        s.claim_enrolment("alice", CODE),
        s.claim_enrolment("alice", CODE),
        s.claim_enrolment("alice", CODE)
    );
    let won = [a, b, c].into_iter().filter(|r| matches!(r, Ok(Some(_)))).count();
    assert_eq!(won, 1);
    assert!(!s.take_enrolment("alice", CODE).await.unwrap());
    // A code that was claimed but could not be used (the passkey was not stored) is given back.
    write_code(&s, "bob", CODE).await;
    let claimed = s.claim_enrolment("bob", CODE).await.unwrap().unwrap();
    assert!(!s.take_enrolment("bob", CODE).await.unwrap());
    s.end_enrolment("bob", Some(claimed)).await;
    assert!(s.take_enrolment("bob", CODE).await.unwrap());
}

/// F-18. A session ends when the passkey it was opened with is removed; one opened with another passkey
/// of the same person stays. While OpenBao cannot be asked, sessions stay.
#[tokio::test]
async fn a_session_ends_when_its_passkey_is_removed() {
    let (s, mock) = setup().await;
    let (base, sessions) = serve_app_with_sessions(&s).await;
    let (lost, kept) = (Authenticator::new(), Authenticator::new());
    let lost_session = enrol(&s, &base, "alice", &lost).await;
    let kept_session = enrol(&s, &base, "alice", &kept).await;
    let me = |session: &str| {
        let session = session.to_owned();
        let base = base.clone();
        async move {
            call(&base, "GET", "/app/api/me", &session, None)
                .await
                .status()
                .as_u16()
        }
    };
    assert_eq!((me(&lost_session).await, me(&kept_session).await), (200, 200));

    // The administrator removes the lost phone's passkey.
    let mut p: PersonState = serde_json::from_value(stored(&mock, "persons/alice")).unwrap();
    assert_eq!(p.passkeys.len(), 2);
    p.passkeys.retain(|k| {
        let id: &[u8] = k.cred_id().as_ref();
        id != lost.id
    });
    s.bao.put("persons/alice", &p).await.unwrap();

    sessions.make_checks_due().await;
    mock.lock().unwrap().down = true;
    assert_eq!(
        me(&lost_session).await,
        200,
        "an OpenBao outage must not sign everyone out"
    );
    mock.lock().unwrap().down = false;
    assert_eq!(me(&lost_session).await, 401, "the session outlived its passkey");
    assert_eq!(me(&lost_session).await, 401);
    assert_eq!(me(&kept_session).await, 200);
    // And the lost phone cannot act on what it still shows.
    let deny = call(
        &base,
        "POST",
        "/app/api/requests/aaaaaaaaaaaaaaaa/deny",
        &lost_session,
        None,
    )
    .await;
    assert_eq!(deny.status(), 401);
}

/// F-19. Two writers of one person's record at the same time: neither change is lost.
#[tokio::test]
async fn concurrent_changes_to_a_person_are_both_kept() {
    let (s, mock) = setup().await;
    let sub = |n: u8| PushSubscription {
        endpoint: format!("https://fcm.googleapis.com/fcm/send/{n}"),
        p256dh: String::new(),
        auth: String::new(),
        added: n.into(),
    };
    s.update_person("alice", |p| {
        p.push.push(sub(0));
        Ok(())
    })
    .await
    .unwrap();
    // Both read the same version; the slow write makes sure of it.
    mock.lock().unwrap().slow_put_of = Some("persons/alice".into());
    let add = |n: u8| {
        let s = s.clone();
        async move {
            s.update_person("alice", |p| {
                p.push.push(sub(n));
                Ok(())
            })
            .await
        }
    };
    let (a, b) = tokio::join!(add(1), add(2));
    a.unwrap();
    b.unwrap();
    mock.lock().unwrap().slow_put_of = None;

    // An administrator's change in between is not overwritten either: here, a subscription removed.
    let mut p = s.person("alice").await.unwrap();
    let mut added: Vec<u64> = p.push.iter().map(|x| x.added).collect();
    added.sort();
    assert_eq!(added, [0, 1, 2], "a concurrent change was lost");
    p.push.retain(|x| x.added != 0);
    mock.lock().unwrap().slow_put_of = Some("persons/alice".into());
    // Their write lands between our read and our write (ours is the slow one).
    let admins = json!({ "v": p });
    let (ours, _) = tokio::join!(add(3), async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let mut g = mock.lock().unwrap();
        g.kv.get_mut("persons/alice").unwrap().push(admins);
    });
    ours.unwrap();
    let mut added: Vec<u64> = s.person("alice").await.unwrap().push.iter().map(|x| x.added).collect();
    added.sort();
    assert_eq!(added, [1, 2, 3], "the removed entry came back, or the new one was lost");
    // A name outside the catalogue never becomes a storage path.
    assert!(s.person("../state/vapid").await.is_err());
    assert!(s.update_person("mallory", |_| Ok(())).await.is_err());
}

/// F-20. What an agent sends is checked for form: namespace, reason, TTL.
#[tokio::test]
async fn an_agents_request_is_checked_for_form() {
    let (s, mock) = setup().await;
    let secret = s
        .create_link(
            "alice",
            vec!["operate".into(), "read".into()],
            20,
            Duration::from_secs(900),
        )
        .await
        .unwrap();
    let link = s.link_by_secret(&secret).await.unwrap().unwrap();
    let hour = Duration::from_secs(3600);
    assert!(s.check_ask(&link, &ask("operate", "shop", hour)).is_ok());
    for ns in ["", "Shop", "shop ", "shop\n", "shop/../kube-system", "-shop", "blog"] {
        assert!(
            s.check_ask(&link, &ask("operate", ns, hour)).is_err(),
            "namespace {ns:?}"
        );
    }
    for reason in [
        "",
        "  ",
        "line one\nline two",
        "bell\u{7}",
        "hidden\u{200b}",
        "turned\u{202e}",
        "isolate\u{2066}",
    ] {
        let mut a = ask("read", "", hour);
        a.reason = reason.into();
        assert!(s.check_ask(&link, &a).is_err(), "reason {reason:?}");
    }
    let mut a = ask("read", "", hour);
    a.reason = "Größe prüfen: Pods in »shop« zählen".into();
    assert!(s.check_ask(&link, &a).is_ok(), "ordinary text in any language is fine");
    a.reason = "x".repeat(501);
    assert!(s.check_ask(&link, &a).is_err());
    for (ttl, ok) in [
        (599_000, false),
        (600_000, true),
        (600_500, false),
        (8 * 3_600_000, true),
        (8 * 3_600_000 + 1000, false),
    ] {
        assert_eq!(
            s.check_ask(&link, &ask("read", "", Duration::from_millis(ttl))).is_ok(),
            ok,
            "ttl {ttl} ms"
        );
    }
    // Refusals are for the agent to read; they are not internal errors.
    let e = s.check_ask(&link, &ask("operate", "Shop", hour)).unwrap_err();
    assert_eq!(e.downcast_ref::<Refusal>().unwrap().code, "invalid_input");

    // The stored key is the parsed key only, and at mint it must still be the key that was approved.
    let mut padded = ask("read", "", hour);
    padded
        .public_key_pem
        .push_str("-----BEGIN JUNK-----\nAAAA\n-----END JUNK-----\n");
    let r = s.create_request(&secret, padded).await.unwrap();
    assert_eq!(
        stored(&mock, &format!("requests/{}", r.id))["public_key_pem"],
        agent_pem()
    );
    let mut swapped = r.clone();
    let other = openssl::pkey::PKey::from_rsa(openssl::rsa::Rsa::generate(3072).unwrap()).unwrap();
    swapped.public_key_pem = String::from_utf8(other.public_key_to_pem().unwrap()).unwrap();
    s.bao.put(&format!("requests/{}", r.id), &swapped).await.unwrap();
    assert!(s.approve(&r.id, "alice", r.grant.clone()).await.is_err());
    assert!(
        mock.lock().unwrap().mints.is_empty(),
        "minted for a key other than the approved one"
    );
}

/// F-08. Past the limit a source gets 429 with `Retry-After`, on the link routes and on the sign-in start;
/// on the latter per name, so that calls for one name do not lock out another.
#[tokio::test]
async fn unauthenticated_routes_are_rate_limited() {
    let (s, mock) = setup_with(|settings| {
        settings.rate_link = 60;
        settings.rate_signin = 30;
    })
    .await;
    let agent = serve_agent_api(&s).await;
    let http = reqwest::Client::new();
    let secret = "a".repeat(43);
    for _ in 0..10 {
        assert_eq!(
            http.get(format!("{agent}/l/{secret}")).send().await.unwrap().status(),
            404
        );
    }
    let resp = http
        .get(format!("{agent}/l/{secret}/requests/aaaaaaaaaaaaaaaa"))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 429);
    let wait: u64 = resp.headers()["retry-after"].to_str().unwrap().parse().unwrap();
    assert!((1..=2).contains(&wait));
    assert_eq!(resp.json::<Value>().await.unwrap()["status"], 429);

    let app = serve_app(&s).await;
    let start = |person: &'static str| post(&app, "/app/api/login/start", json!({ "person": person }));
    for _ in 0..10 {
        assert_eq!(start("alice").await.status(), 200);
    }
    let resp = start("alice").await;
    assert_eq!(resp.status(), 429);
    assert!(resp.headers().contains_key("retry-after"));
    assert_eq!(resp.json::<Value>().await.unwrap()["code"], "rate_limited");
    assert_eq!(start("bob").await.status(), 200, "calls for alice locked bob out");
    let enrol = post(&app, "/app/api/enrol/start", json!({ "person": "alice", "code": CODE })).await;
    assert_eq!(
        enrol.status(),
        429,
        "enrolment and sign-in starts share the allowance of a name"
    );
    // A limited call does not reach OpenBao.
    let before = mock.lock().unwrap().kv.len();
    assert_eq!(start("alice").await.status(), 429);
    assert_eq!(mock.lock().unwrap().kv.len(), before);
}

/// Behind a proxy that is named as trusted, the limit follows the client the proxy names; without that
/// setting the same header changes nothing.
#[tokio::test]
async fn a_trusted_proxy_separates_its_clients() {
    for trusted in [true, false] {
        let (s, _mock) = setup_with(|settings| settings.rate_signin = 30).await;
        let rule = if trusted {
            guard::ClientAddr::new(&["127.0.0.1".into()], Some("X-Forwarded-For")).unwrap()
        } else {
            guard::ClientAddr::new(&[], None).unwrap()
        };
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        let router = app::routes(s.clone(), Arc::new(app::Sessions::default()))
            .layer(middleware::from_fn_with_state(Arc::new(rule), guard::client_addr))
            .into_make_service_with_connect_info::<std::net::SocketAddr>();
        tokio::spawn(async move { axum::serve(l, router).await.unwrap() });
        let start = |client: &'static str| {
            reqwest::Client::new()
                .post(format!("{base}/app/api/login/start"))
                .header("Origin", ORIGIN)
                .header("X-Forwarded-For", client)
                .json(&json!({ "person": "alice" }))
                .send()
        };
        for _ in 0..10 {
            assert_eq!(start("198.51.100.1").await.unwrap().status(), 200);
        }
        assert_eq!(start("198.51.100.1").await.unwrap().status(), 429);
        let other = start("198.51.100.2").await.unwrap().status();
        assert_eq!(other, if trusted { 200 } else { 429 }, "trusted proxy: {trusted}");
    }
}

/// F-06. A revocation that OpenBao could not complete is finished by the sweep, whether the lease could not
/// be revoked or not even the record could be written. Until then the grant is not served, also not after
/// a reload.
#[tokio::test]
async fn a_pending_revocation_is_completed_by_the_sweep() {
    let (s, mock) = setup().await;

    // The lease cannot be revoked: the record says `revoking`.
    let a = pending_request(&s, "read", "").await;
    s.approve(&a.id, "alice", a.grant.clone()).await.unwrap();
    let live = s.authorize(&a.id, "tok-1").await.unwrap();
    let ended = tokio::spawn(live.ended());
    mock.lock().unwrap().fail_revoke = true;
    let e = s.revoke(&a.id, "alice").await.unwrap_err();
    assert!(e.is::<RevocationPending>());
    tokio::time::timeout(Duration::from_secs(1), ended)
        .await
        .expect("streams open under the grant were not cut")
        .unwrap();
    let key = format!("requests/{}", a.id);
    assert_eq!(stored(&mock, &key)["status"], "revoking");
    assert_eq!(stored(&mock, &key)["revoked_by"], "alice");
    assert!(stored(&mock, &key)["sealed"].is_null());
    s.sweep().await.unwrap();
    assert_eq!(
        stored(&mock, &key)["status"],
        "revoking",
        "still failing: nothing may claim it is done"
    );
    mock.lock().unwrap().fail_revoke = false;
    s.sweep().await.unwrap();
    assert_eq!(stored(&mock, &key)["status"], "revoked");
    assert_eq!(mock.lock().unwrap().revoked, ["kubernetes/creds/vibegrant-read/1"]);
    // Asking again is answered as for any grant that is over.
    assert!(s.revoke(&a.id, "alice").await.unwrap_err().is::<Refusal>());

    // OpenBao is unreachable altogether: the intent is kept in memory and recorded when it is back.
    let b = pending_request(&s, "read", "").await;
    s.approve(&b.id, "alice", b.grant.clone()).await.unwrap();
    assert!(s.authorize(&b.id, "tok-2").await.is_some());
    mock.lock().unwrap().down = true;
    assert!(s.revoke(&b.id, "alice").await.unwrap_err().is::<RevocationPending>());
    assert!(
        s.sweep().await.is_err(),
        "the sweep cannot list anything while OpenBao is down"
    );
    mock.lock().unwrap().down = false;
    let key = format!("requests/{}", b.id);
    assert_eq!(
        stored(&mock, &key)["status"],
        "approved",
        "nothing could be written yet"
    );
    s.reload_live().await.unwrap();
    assert!(
        s.authorize(&b.id, "tok-2").await.is_none(),
        "a reload admitted a grant under revocation"
    );
    s.sweep().await.unwrap();
    assert_eq!(stored(&mock, &key)["status"], "revoked");
    assert_eq!(mock.lock().unwrap().revoked.len(), 2);

    // Someone who may not approve the entitlement cannot revoke it, and the grant stays live.
    let c = pending_request(&s, "read", "").await;
    s.approve(&c.id, "alice", c.grant.clone()).await.unwrap();
    assert_eq!(
        s.revoke(&c.id, "carol")
            .await
            .unwrap_err()
            .downcast_ref::<Refusal>()
            .unwrap()
            .code,
        "forbidden"
    );
    assert!(s.authorize(&c.id, "tok-3").await.is_some());
}

/// F-05. A stream's end signal fires at the grant's expiry without anyone revoking.
#[tokio::test]
async fn a_grants_streams_end_at_its_expiry() {
    let (s, _mock) = setup().await;
    let r = pending_request(&s, "read", "").await;
    s.approve(&r.id, "alice", r.grant.clone()).await.unwrap();
    let mut live = s.authorize(&r.id, "tok-1").await.unwrap();
    assert!(
        tokio::time::timeout(Duration::from_millis(100), live.ended())
            .await
            .is_err(),
        "a grant with an hour left ended"
    );
    live.expires = now() + 1;
    tokio::time::timeout(Duration::from_secs(3), live.ended())
        .await
        .expect("the stream outlived its grant");
}

/// F-04. Closing a link ends its pending requests with a stated reason; one that slipped in while the link
/// was being closed is refused at approval and ended by the sweep; decided requests are left alone.
#[tokio::test]
async fn closing_a_link_ends_its_pending_requests() {
    let (s, mock) = setup().await;
    let secret = s
        .create_link("alice", vec!["read".into()], 5, Duration::from_secs(900))
        .await
        .unwrap();
    let hour = Duration::from_secs(3600);
    let approved = s.create_request(&secret, ask("read", "", hour)).await.unwrap();
    s.approve(&approved.id, "alice", approved.grant.clone()).await.unwrap();
    let pending = s.create_request(&secret, ask("read", "", hour)).await.unwrap();
    let elsewhere = pending_request(&s, "read", "").await; // through another link
    s.revoke_link(&pending.link, "alice").await.unwrap();

    let rec = stored(&mock, &format!("requests/{}", pending.id));
    assert_eq!(rec["status"], "denied");
    assert_eq!(rec["denied_reason"], "link_revoked");
    assert_eq!(rec["denied_by"], "alice");
    assert!(rec["denied_at"].as_u64().is_some(), "the time of a denial is recorded");
    // Who closed the link, and when, is part of the link's record.
    let link = stored(&mock, &format!("links/{}", pending.link));
    assert_eq!(link["revoked_by"], "alice");
    assert!(link["revoked_at"].as_u64().is_some());
    assert_eq!(
        stored(&mock, &format!("requests/{}", approved.id))["status"],
        "approved"
    );
    assert_eq!(
        stored(&mock, &format!("requests/{}", elsewhere.id))["status"],
        "pending"
    );
    assert!(
        s.create_request(&secret, ask("read", "", hour)).await.is_err(),
        "a closed link took a request"
    );
    // The agent that polls sees the end.
    let (r, sealed) = s.take_sealed(&secret, &pending.id).await.unwrap().unwrap();
    assert!(r.status == Status::Denied && sealed.is_none());

    // A request written just after the link was closed (its use was counted just before).
    let mut straggler = pending.clone();
    straggler.id = "straggler0000000".into();
    straggler.grant.request = straggler.id.clone();
    straggler.status = Status::Pending;
    s.bao.put("requests/straggler0000000", &straggler).await.unwrap();
    let e = s
        .approve(&straggler.id, "alice", straggler.grant.clone())
        .await
        .unwrap_err();
    assert_eq!(e.downcast_ref::<Refusal>().unwrap().code, "conflict");
    s.sweep().await.unwrap();
    let rec = stored(&mock, "requests/straggler0000000");
    assert_eq!(
        (rec["status"].as_str(), rec["denied_reason"].as_str()),
        (Some("denied"), Some("link_revoked"))
    );
    assert!(mock.lock().unwrap().mints.len() == 1);
}

/// F-13. A 404 from OpenBao means "absent" only for a read; for a write it is a wrong mount, not success.
#[tokio::test]
async fn a_write_to_a_wrong_mount_is_an_error() {
    let (s, _mock) = setup().await;
    let mut settings = s.settings.clone();
    settings.bao_kv_mount = "no-such-mount".into();
    let wrong = crate::bao::Bao::new(&settings).unwrap();
    assert!(wrong.get::<String>("state/vapid").await.unwrap().is_none());
    assert!(
        wrong.put("state/vapid", &"x").await.is_err(),
        "a write that went nowhere was reported as done"
    );
    assert!(wrong.put_cas("state/vapid", &"x", 0).await.is_err());
    // And check-and-set itself: a stale version is refused, as is creating what exists.
    let (_, version) = s.bao.get_versioned::<String>("state/vapid").await.unwrap().unwrap();
    let e = s.bao.put_cas("state/vapid", &"x", version + 1).await.unwrap_err();
    assert!(e.is::<crate::bao::Conflict>());
    assert!(
        s.bao
            .put_cas("state/vapid", &"x", 0)
            .await
            .unwrap_err()
            .is::<crate::bao::Conflict>()
    );
}

/// F-23. A listener as `main` builds it: a connection that sends no request is closed after the header
/// timeout, while one that talks is served.
#[tokio::test]
async fn a_silent_connection_is_closed() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let handle = axum_server::Handle::new();
    let mut server = axum_server::bind("127.0.0.1:0".parse().unwrap())
        .acceptor(guard::Capped::new(axum_server::accept::DefaultAcceptor::new(), 8, 0))
        .handle(handle.clone());
    server
        .http_builder()
        .http1()
        .timer(hyper_util::rt::TokioTimer::new())
        .header_read_timeout(Duration::from_secs(1));
    let router = axum::Router::new().route("/", axum::routing::get(|| async { "ok" }));
    tokio::spawn(server.serve(router.into_make_service()));
    let addr = handle.listening().await.unwrap();

    let mut talking = tokio::net::TcpStream::connect(addr).await.unwrap();
    talking.write_all(b"GET / HTTP/1.1\r\nHost: x\r\n\r\n").await.unwrap();
    let mut buf = [0u8; 512];
    let n = talking.read(&mut buf).await.unwrap();
    assert!(std::str::from_utf8(&buf[..n]).unwrap().starts_with("HTTP/1.1 200"));
    // Kept alive and then idle, it is closed as well: the wait for the next request's headers is timed.
    let idle = tokio::time::timeout(Duration::from_secs(5), async {
        let mut rest = vec![];
        talking.read_to_end(&mut rest).await
    })
    .await;
    assert!(idle.is_ok(), "an idle kept-alive connection stayed open");

    let mut silent = tokio::net::TcpStream::connect(addr).await.unwrap();
    silent.write_all(b"GET / HTTP/1.1\r\nHost:").await.unwrap(); // and nothing more
    let closed = tokio::time::timeout(Duration::from_secs(5), async {
        let mut rest = vec![];
        silent.read_to_end(&mut rest).await
    })
    .await;
    assert!(
        closed.is_ok(),
        "a connection that never finished its request headers stayed open"
    );
}
