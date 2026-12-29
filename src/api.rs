//! The agent side: everything under a link's secret. Without a valid secret nothing answers.

use std::time::Duration;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, FromRequest, Multipart, Path, Request, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use serde_json::json;
use tokio::sync::SemaphorePermit;

use crate::{
    guard::Source,
    metrics,
    model::Status,
    state::{Ask, Refusal, Shared},
};

/// A request holds a public key, a reason and three short fields; nothing an agent sends needs more.
const MAX_BODY: usize = 64 * 1024;

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/l/{secret}", get(instructions))
        .route("/l/{secret}/requests", axum::routing::post(create))
        .route("/l/{secret}/requests/{id}", get(poll))
        .layer(DefaultBodyLimit::max(MAX_BODY))
}

fn not_found() -> Response {
    StatusCode::NOT_FOUND.into_response()
}

fn problem(status: StatusCode, detail: impl std::fmt::Display) -> Response {
    (
        status,
        [(header::CONTENT_TYPE, "application/problem+json")],
        json!({ "status": status.as_u16(), "title": status.canonical_reason(), "detail": detail.to_string() })
            .to_string(),
    )
        .into_response()
}

/// The answer to an internal failure: the same fixed text whatever went wrong. What went wrong (OpenBao's
/// address, its paths and its own error text) goes to the log only.
fn unavailable(e: &anyhow::Error) -> Response {
    tracing::error!(error = %format!("{e:#}"), "link API: internal failure");
    problem(StatusCode::SERVICE_UNAVAILABLE, "temporarily unavailable")
}

/// Rate and concurrency limits for the link routes. They come before anything else, so a caller without a
/// link cannot make vibegrant ask OpenBao more often than the limit allows. A 429 tells nothing about links.
fn admit(s: &Shared, source: std::net::IpAddr) -> Result<SemaphorePermit<'_>, Response> {
    let busy = |after: u64| {
        metrics::global().rate_limited(metrics::Route::Link);
        let mut r = problem(StatusCode::TOO_MANY_REQUESTS, "too many requests; wait and try again");
        if let Ok(v) = header::HeaderValue::from_str(&after.to_string()) {
            r.headers_mut().insert(header::RETRY_AFTER, v);
        }
        r
    };
    s.limits.link.check(source).map_err(busy)?;
    s.limits.link_slots.try_acquire().map_err(|_| busy(1))
}

async fn instructions(State(s): State<Shared>, Source(source): Source, Path(secret): Path<String>) -> Response {
    let _slot = match admit(&s, source) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let link = match s.link_by_secret(&secret).await {
        Ok(Some(l)) => l,
        Ok(None) => return not_found(),
        Err(e) => return unavailable(&e),
    };
    let base = format!("{}/l/{secret}", s.settings.origin());
    let mut offers = String::new();
    for name in &link.entitlements {
        let Some(e) = s.catalogue.entitlements.get(name) else {
            continue;
        };
        let scope = if e.cluster_wide {
            "cluster-wide (leave namespace empty)".to_owned()
        } else {
            format!("namespace: one of {}", e.namespaces.join(", "))
        };
        offers.push_str(&format!(
            "- {name}: {}\n  allows: {}\n  {scope}\n  ttl: {} to {}\n",
            e.description,
            e.permissions,
            humantime::format_duration(crate::state::MIN_TTL),
            humantime::format_duration(e.max_ttl)
        ));
    }
    let example = link.entitlements.first().cloned().unwrap_or_default();
    let text = format!(
        r#"vibegrant: Kubernetes access, approved by a human.

This link lets you ask for access once a person approves it. You get a kubeconfig encrypted to a key only you
hold. Never print or share the private key or the decrypted kubeconfig.

Offered here:
{offers}
Ask for the least access and the shortest time that does the job: the person sees both and decides on them.

1. Make a key pair and keep the private key to yourself:

   openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:3072 -out vibegrant.key
   openssl pkey -in vibegrant.key -pubout -out vibegrant.pub

2. Ask (namespace empty for cluster-wide entitlements; reason: what you need it for, in one sentence of
   plain text on one line; ttl in whole seconds, minutes or hours):

   curl -sS {base}/requests -F 'public_key=<vibegrant.pub' -F entitlement={example} \
     -F namespace= -F ttl=1h --form-string 'reason=...'

   The answer holds your request "id" and "key_fingerprint". Tell your user that a request awaits their
   approval, and show them the first 16 characters of the fingerprint: the approval screen shows the same
   16 as "Agent key", which is how they tell your request from one that somebody else made with this link.

3. Poll every 5 seconds until "status" is no longer "pending" (requests lapse after an hour). The first
   answer with "approved" carries "kubeconfig_cms", and only that one, so always save the answer:

   curl -sS {base}/requests/<id> -o answer.json; grep -o '"status":"[a-z]*"' answer.json

4. Decrypt:

   python3 -c 'import json; print(json.load(open("answer.json"))["kubeconfig_cms"])' > kubeconfig.cms
   openssl cms -decrypt -inform PEM -in kubeconfig.cms -inkey vibegrant.key -out kubeconfig
   export KUBECONFIG=$PWD/kubeconfig
   kubectl get ns

The kubeconfig works until its ttl ends or the person revokes it; commands still running then (exec, logs -f,
port-forward, watch) are cut off, and kubectl answers from then on that you must be logged in to the server:
"{ended}". If you need more, ask again through a new link. If an answer has
status 429, wait as many seconds as its Retry-After header says and repeat the call.

kubectl get --raw takes its path from the root of the server, not from the address in the kubeconfig. Write the
path of that address in front of it: kubectl get --raw {root}k8s/<id>/version (with the "id" of your request).
"#,
        ended = crate::ended::MESSAGE,
        root = s.settings.root(),
    );
    ([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], text).into_response()
}

#[derive(Deserialize)]
struct AskJson {
    entitlement: String,
    #[serde(default)]
    namespace: String,
    ttl: String,
    reason: String,
    public_key: String,
}

async fn read_ask(req: Request, s: &Shared) -> Result<Ask, Response> {
    let ct = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned();
    let raw = if ct.starts_with("multipart/form-data") {
        let mut mp = Multipart::from_request(req, s)
            .await
            .map_err(|e| problem(StatusCode::BAD_REQUEST, e))?;
        let mut v = serde_json::Map::new();
        while let Some(f) = mp.next_field().await.map_err(|e| problem(StatusCode::BAD_REQUEST, e))? {
            let name = f.name().unwrap_or("").to_owned();
            let text = f.text().await.map_err(|e| problem(StatusCode::BAD_REQUEST, e))?;
            if text.len() > 8192 {
                return Err(problem(StatusCode::PAYLOAD_TOO_LARGE, format!("{name} is too long")));
            }
            v.insert(name, json!(text));
        }
        serde_json::from_value::<AskJson>(serde_json::Value::Object(v))
            .map_err(|e| problem(StatusCode::BAD_REQUEST, e))?
    } else {
        let Json(a) = Json::<AskJson>::from_request(req, s)
            .await
            .map_err(|e| problem(StatusCode::BAD_REQUEST, e))?;
        a
    };
    let ttl: Duration =
        humantime::parse_duration(raw.ttl.trim()).map_err(|e| problem(StatusCode::BAD_REQUEST, format!("ttl: {e}")))?;
    Ok(Ask {
        entitlement: raw.entitlement.trim().to_owned(),
        namespace: raw.namespace.trim().to_owned(),
        ttl,
        reason: raw.reason.trim().to_owned(),
        public_key_pem: raw.public_key,
    })
}

async fn create(State(s): State<Shared>, Source(source): Source, Path(secret): Path<String>, req: Request) -> Response {
    let _slot = match admit(&s, source) {
        Ok(p) => p,
        Err(r) => return r,
    };
    match s.link_by_secret(&secret).await {
        Ok(Some(_)) => {}
        Ok(None) => return not_found(),
        Err(e) => return unavailable(&e),
    }
    // The slot is held while the body arrives; a body that never ends must not keep it.
    let ask = match tokio::time::timeout(crate::guard::BODY_READ, read_ask(req, &s)).await {
        Ok(Ok(a)) => a,
        Ok(Err(r)) => return r,
        Err(_) => return problem(StatusCode::REQUEST_TIMEOUT, "the request body did not arrive in time"),
    };
    match s.create_request(&secret, ask).await {
        Ok(r) => (
            StatusCode::CREATED,
            Json(json!({
                "id": r.id,
                "status": r.status,
                "poll": format!("{}/l/{secret}/requests/{}", s.settings.origin(), r.id),
                "key_fingerprint": r.grant.key_fingerprint,
            })),
        )
            .into_response(),
        // What the agent got wrong is told to it; the link having gone meanwhile looks like no link.
        Err(e) => match e.downcast_ref::<Refusal>() {
            Some(r) if r.code == "not_found" => not_found(),
            Some(r) => problem(StatusCode::UNPROCESSABLE_ENTITY, &r.text),
            None => unavailable(&e),
        },
    }
}

async fn poll(State(s): State<Shared>, Source(source): Source, Path((secret, id)): Path<(String, String)>) -> Response {
    let _slot = match admit(&s, source) {
        Ok(p) => p,
        Err(r) => return r,
    };
    let (r, sealed) = match s.take_sealed(&secret, &id).await {
        Ok(Some(x)) => x,
        Ok(None) => return not_found(),
        Err(e) => return unavailable(&e),
    };
    // To the agent a grant whose revocation is under way is revoked: the proxy already refuses it.
    let status = if r.status == Status::Revoking {
        Status::Revoked
    } else {
        r.status.clone()
    };
    let mut body = json!({
        "id": r.id,
        "status": status,
        "entitlement": r.grant.entitlement,
        "namespace": r.grant.namespace,
        "ttl_seconds": r.grant.ttl_secs,
    });
    if let Some(exp) = r.expires {
        body["expires"] = json!(exp);
    }
    if let Some(c) = sealed {
        body["kubeconfig_cms"] = json!(c);
    } else if r.status == Status::Approved && r.delivered {
        body["note"] = json!("the kubeconfig was already delivered");
    }
    Json(body).into_response()
}
