//! Tests of the security fixes that the reviewer's regression tests (`security_regressions.rs`) do not
//! cover. Same stand-in for OpenBao; the HTTP routes are served in-process.

use std::sync::Arc;

use axum::middleware;
use serde_json::{Value, json};

use crate::{
    app, guard,
    state::{Shared, security_regressions::*},
};

const ORIGIN: &str = "https://grant.example.org";

/// The app as `main` serves it: its routes behind the header layer.
async fn serve_app(s: &Shared) -> String {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    let router = app::routes(s.clone(), Arc::new(app::Sessions::default()))
        .layer(middleware::from_fn_with_state(true, guard::headers));
    tokio::spawn(async move { axum::serve(l, router).await.unwrap() });
    format!("http://{addr}")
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
