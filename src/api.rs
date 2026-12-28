//! The agent side: everything under a link's secret. Without a valid secret nothing answers.

use std::time::Duration;

use axum::{
    Json, Router,
    extract::{FromRequest, Multipart, Path, Request, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use serde_json::json;

use crate::{
    model::Status,
    state::{Ask, Shared},
};

pub fn routes() -> Router<Shared> {
    Router::new()
        .route("/l/{secret}", get(instructions))
        .route("/l/{secret}/requests", axum::routing::post(create))
        .route("/l/{secret}/requests/{id}", get(poll))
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

async fn instructions(State(s): State<Shared>, Path(secret): Path<String>) -> Response {
    let link = match s.link_by_secret(&secret).await {
        Ok(Some(l)) => l,
        Ok(None) => return not_found(),
        Err(e) => return problem(StatusCode::SERVICE_UNAVAILABLE, e),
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
            "- {name}: {}\n  allows: {}\n  {scope}\n  ttl: at most {}\n",
            e.description,
            e.permissions,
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
1. Make a key pair and keep the private key to yourself:

   openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:3072 -out vibegrant.key
   openssl pkey -in vibegrant.key -pubout -out vibegrant.pub

2. Ask (namespace empty for cluster-wide entitlements; reason: what you need it for, in one sentence):

   curl -sS {base}/requests -F 'public_key=<vibegrant.pub' -F entitlement={example} \
     -F namespace= -F ttl=1h --form-string 'reason=...'

   The answer holds your request "id". Tell your user that a request awaits their approval.

3. Poll every 5 seconds until "status" is no longer "pending" (requests lapse after an hour). The first
   answer with "approved" carries "kubeconfig_cms", and only that one, so always save the answer:

   curl -sS {base}/requests/<id> -o answer.json; grep -o '"status":"[a-z]*"' answer.json

4. Decrypt:

   python3 -c 'import json; print(json.load(open("answer.json"))["kubeconfig_cms"])' > kubeconfig.cms
   openssl cms -decrypt -inform PEM -in kubeconfig.cms -inkey vibegrant.key -out kubeconfig
   export KUBECONFIG=$PWD/kubeconfig
   kubectl get ns

The kubeconfig works until its ttl ends or the person revokes it. If you need more, ask again through a new link.
"#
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

async fn create(State(s): State<Shared>, Path(secret): Path<String>, req: Request) -> Response {
    match s.link_by_secret(&secret).await {
        Ok(Some(_)) => {}
        Ok(None) => return not_found(),
        Err(e) => return problem(StatusCode::SERVICE_UNAVAILABLE, e),
    }
    let ask = match read_ask(req, &s).await {
        Ok(a) => a,
        Err(r) => return r,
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
        Err(e) => problem(StatusCode::UNPROCESSABLE_ENTITY, e),
    }
}

async fn poll(State(s): State<Shared>, Path((secret, id)): Path<(String, String)>) -> Response {
    let (r, sealed) = match s.take_sealed(&secret, &id).await {
        Ok(Some(x)) => x,
        Ok(None) => return not_found(),
        Err(e) => return problem(StatusCode::SERVICE_UNAVAILABLE, e),
    };
    let mut body = json!({
        "id": r.id,
        "status": r.status,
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
