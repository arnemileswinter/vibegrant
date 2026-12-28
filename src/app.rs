//! The approvers' app: passkey sign-in, pending requests, approve/deny, links, grants, push subscription.

use std::{collections::HashMap, sync::Arc, time::Duration};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::Mutex;
use webauthn_rs::prelude::{
    PasskeyAuthentication, PasskeyRegistration, PublicKeyCredential, RegisterPublicKeyCredential,
};

use crate::{
    model::{Grant, PushSubscription, Status, now, random_token},
    state::{Shared, event, person_uuid},
};

const SESSION_SECS: u64 = 12 * 3600;
const COOKIE: &str = "vibegrant_session";

/// Ceremonies in flight and signed-in sessions; both live only in memory.
#[derive(Default)]
pub struct Sessions {
    sessions: Mutex<HashMap<String, (String, u64)>>,
    ceremonies: Mutex<HashMap<String, Ceremony>>,
}

impl Sessions {
    async fn begin(&self, c: Ceremony) -> String {
        let id = random_token(16);
        let mut m = self.ceremonies.lock().await;
        // Abandoned ceremonies are dropped wholesale rather than piling up.
        if m.len() > 256 {
            m.clear();
        }
        m.insert(id.clone(), c);
        id
    }
}

enum Ceremony {
    Enrol {
        person: String,
        state: PasskeyRegistration,
    },
    Login {
        person: String,
        state: PasskeyAuthentication,
    },
    /// A step-up for one action: approving exactly `grant`, or creating a link.
    Act {
        person: String,
        state: PasskeyAuthentication,
        action: Action,
    },
}

#[derive(Clone)]
enum Action {
    Approve {
        request: String,
        grant: Grant,
    },
    Link {
        entitlements: Vec<String>,
        max_requests: u32,
        valid: Duration,
    },
}

#[derive(Clone)]
pub struct AppState {
    pub s: Shared,
    pub sessions: Arc<Sessions>,
}

pub fn routes(s: Shared) -> Router {
    let st = AppState {
        s,
        sessions: Arc::new(Sessions::default()),
    };
    Router::new()
        .route(
            "/app",
            get(|| async { asset("text/html; charset=utf-8", include_str!("../app/index.html")) }),
        )
        .route(
            "/app/",
            get(|| async { asset("text/html; charset=utf-8", include_str!("../app/index.html")) }),
        )
        .route(
            "/app/sw.js",
            get(|| async { asset("text/javascript", include_str!("../app/sw.js")) }),
        )
        .route(
            "/app/app.js",
            get(|| async { asset("text/javascript", include_str!("../app/app.js")) }),
        )
        .route(
            "/app/manifest.webmanifest",
            get(|| async { asset("application/manifest+json", include_str!("../app/manifest.webmanifest")) }),
        )
        .route("/app/api/enrol/start", post(enrol_start))
        .route("/app/api/enrol/finish", post(enrol_finish))
        .route("/app/api/login/start", post(login_start))
        .route("/app/api/login/finish", post(login_finish))
        .route("/app/api/logout", post(logout))
        .route("/app/api/me", get(me))
        .route("/app/api/push", post(push_subscribe))
        .route("/app/api/requests", get(requests))
        .route("/app/api/requests/{id}/approve", post(approve_start))
        .route("/app/api/requests/{id}/deny", post(deny))
        .route("/app/api/requests/{id}/revoke", post(revoke))
        .route("/app/api/links", get(links).post(link_start))
        .route("/app/api/links/{id}/revoke", post(link_revoke))
        .route("/app/api/act/finish", post(act_finish))
        .with_state(st)
}

fn asset(ct: &'static str, body: &'static str) -> Response {
    (
        [
            (header::CONTENT_TYPE, ct),
            (header::CACHE_CONTROL, "no-cache"),
            (header::HeaderName::from_static("content-security-policy"), "default-src 'self'; style-src 'self' 'unsafe-inline'; connect-src 'self'; img-src 'self' data:; frame-ancestors 'none'; base-uri 'none'"),
        ],
        body,
    )
        .into_response()
}

fn err(status: StatusCode, e: impl std::fmt::Display) -> Response {
    (status, Json(json!({ "error": e.to_string() }))).into_response()
}

fn bad(e: impl std::fmt::Display) -> Response {
    err(StatusCode::BAD_REQUEST, e)
}

async fn signed_in(st: &AppState, headers: &HeaderMap) -> Result<String, Response> {
    let id = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|c| c.trim().strip_prefix(&format!("{COOKIE}=")))
        .next()
        .map(str::to_owned)
        .ok_or_else(|| err(StatusCode::UNAUTHORIZED, "sign in"))?;
    let mut sessions = st.sessions.sessions.lock().await;
    match sessions.get(&id) {
        Some((person, until)) if *until > now() => Ok(person.clone()),
        _ => {
            sessions.remove(&id);
            Err(err(StatusCode::UNAUTHORIZED, "sign in"))
        }
    }
}

async fn start_session(st: &AppState, person: &str) -> Response {
    let id = random_token(32);
    st.sessions
        .sessions
        .lock()
        .await
        .insert(id.clone(), (person.to_owned(), now() + SESSION_SECS));
    let cookie = format!("{COOKIE}={id}; Path=/app; HttpOnly; Secure; SameSite=Strict; Max-Age={SESSION_SECS}");
    ([(header::SET_COOKIE, cookie)], Json(json!({ "person": person }))).into_response()
}

// ---- enrolment

#[derive(Deserialize)]
struct EnrolStart {
    person: String,
    code: String,
}

async fn enrol_start(State(st): State<AppState>, Json(b): Json<EnrolStart>) -> Response {
    if !st.s.known(&b.person) {
        return err(StatusCode::FORBIDDEN, "unknown person or code");
    }
    match st.s.take_enrolment(&b.person, b.code.trim()).await {
        Ok(true) => {}
        Ok(false) => return err(StatusCode::FORBIDDEN, "unknown person or code"),
        Err(e) => return err(StatusCode::SERVICE_UNAVAILABLE, e),
    }
    let existing = st.s.person(&b.person).await.map(|p| p.passkeys).unwrap_or_default();
    let exclude: Vec<_> = existing.iter().map(|k| k.cred_id().clone()).collect();
    match st
        .s
        .webauthn
        .start_passkey_registration(person_uuid(&b.person), &b.person, &b.person, Some(exclude))
    {
        Ok((options, state)) => {
            let cid = st
                .sessions
                .begin(Ceremony::Enrol {
                    person: b.person,
                    state,
                })
                .await;
            Json(json!({ "ceremony": cid, "options": options })).into_response()
        }
        Err(e) => bad(e),
    }
}

#[derive(Deserialize)]
struct EnrolFinish {
    ceremony: String,
    credential: RegisterPublicKeyCredential,
}

async fn enrol_finish(State(st): State<AppState>, Json(b): Json<EnrolFinish>) -> Response {
    let Some(Ceremony::Enrol { person, state }) = st.sessions.ceremonies.lock().await.remove(&b.ceremony) else {
        return bad("no such ceremony");
    };
    match st.s.webauthn.finish_passkey_registration(&b.credential, &state) {
        Ok(pk) => match st.s.add_passkey(&person, pk).await {
            Ok(()) => start_session(&st, &person).await,
            Err(e) => err(StatusCode::SERVICE_UNAVAILABLE, e),
        },
        Err(e) => bad(e),
    }
}

// ---- sign-in

#[derive(Deserialize)]
struct LoginStart {
    person: String,
}

async fn passkey_challenge(st: &AppState, person: &str) -> Result<(Value, PasskeyAuthentication), Response> {
    let keys = st.s.person(person).await.map(|p| p.passkeys).unwrap_or_default();
    if keys.is_empty() || !st.s.known(person) {
        return Err(err(StatusCode::FORBIDDEN, "no passkey for this person"));
    }
    st.s.webauthn
        .start_passkey_authentication(&keys)
        .map(|(o, s)| (serde_json::to_value(o).unwrap_or_default(), s))
        .map_err(bad)
}

async fn login_start(State(st): State<AppState>, Json(b): Json<LoginStart>) -> Response {
    match passkey_challenge(&st, &b.person).await {
        Ok((options, state)) => {
            let cid = st
                .sessions
                .begin(Ceremony::Login {
                    person: b.person,
                    state,
                })
                .await;
            Json(json!({ "ceremony": cid, "options": options })).into_response()
        }
        Err(r) => r,
    }
}

#[derive(Deserialize)]
struct AssertionFinish {
    ceremony: String,
    credential: PublicKeyCredential,
}

/// Verifies an assertion and keeps the passkey's counter current.
async fn verify(
    st: &AppState,
    person: &str,
    state: &PasskeyAuthentication,
    cred: &PublicKeyCredential,
) -> Result<(), Response> {
    let res =
        st.s.webauthn
            .finish_passkey_authentication(cred, state)
            .map_err(|e| err(StatusCode::FORBIDDEN, e))?;
    if !res.user_verified() {
        return Err(err(StatusCode::FORBIDDEN, "user verification is required"));
    }
    if res.needs_update()
        && let Ok(mut p) = st.s.person(person).await
    {
        for k in p.passkeys.iter_mut() {
            k.update_credential(&res);
        }
        let _ = st.s.save_person(person, &p).await;
    }
    Ok(())
}

async fn login_finish(State(st): State<AppState>, Json(b): Json<AssertionFinish>) -> Response {
    let Some(Ceremony::Login { person, state }) = st.sessions.ceremonies.lock().await.remove(&b.ceremony) else {
        return bad("no such ceremony");
    };
    if let Err(r) = verify(&st, &person, &state, &b.credential).await {
        return r;
    }
    event!("signed_in", person = person);
    start_session(&st, &person).await
}

async fn logout(State(st): State<AppState>, headers: HeaderMap) -> Response {
    if let Ok(person) = signed_in(&st, &headers).await {
        st.sessions.sessions.lock().await.retain(|_, (p, _)| *p != person);
    }
    let cookie = format!("{COOKIE}=; Path=/app; HttpOnly; Secure; SameSite=Strict; Max-Age=0");
    ([(header::SET_COOKIE, cookie)], StatusCode::NO_CONTENT).into_response()
}

async fn me(State(st): State<AppState>, headers: HeaderMap) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    let entitlements: Vec<Value> =
        st.s.catalogue
            .entitlements
            .iter()
            .filter(|(name, _)| st.s.catalogue.may_approve(&person, name))
            .map(|(name, e)| {
                json!({
                    "name": name, "description": e.description, "permissions": e.permissions,
                    "cluster_wide": e.cluster_wide, "namespaces": e.namespaces,
                    "max_ttl": humantime::format_duration(e.max_ttl).to_string(), "marks": e.marks, "quorum": e.quorum,
                })
            })
            .collect();
    Json(json!({ "person": person, "entitlements": entitlements, "vapid": st.s.vapid.public_b64() })).into_response()
}

async fn push_subscribe(State(st): State<AppState>, headers: HeaderMap, Json(sub): Json<PushSubscription>) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    if !sub.endpoint.starts_with("https://") {
        return bad("endpoint must be https");
    }
    let mut p = match st.s.person(&person).await {
        Ok(p) => p,
        Err(e) => return err(StatusCode::SERVICE_UNAVAILABLE, e),
    };
    if !p.push.contains(&sub) {
        p.push.push(sub);
        p.push.truncate(10);
    }
    match st.s.save_person(&person, &p).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => err(StatusCode::SERVICE_UNAVAILABLE, e),
    }
}

// ---- requests

async fn requests(State(st): State<AppState>, headers: HeaderMap) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    let all = match st.s.requests().await {
        Ok(r) => r,
        Err(e) => return err(StatusCode::SERVICE_UNAVAILABLE, e),
    };
    let out: Vec<Value> = all
        .into_iter()
        .filter(|r| st.s.catalogue.may_approve(&person, &r.grant.entitlement))
        .map(|r| {
            let e = st.s.catalogue.entitlements.get(&r.grant.entitlement);
            json!({
                "id": r.id,
                "status": r.status,
                "created": r.created,
                "entitlement": r.grant.entitlement,
                "description": e.map(|e| e.description.clone()),
                "permissions": e.map(|e| e.permissions.clone()),
                "marks": e.map(|e| e.marks.clone()),
                "cluster_wide": e.map(|e| e.cluster_wide),
                "namespace": r.grant.namespace,
                "ttl_seconds": r.grant.ttl_secs,
                "reason": r.reason,
                "key_fingerprint": r.grant.key_fingerprint,
                "approvals": r.approvals.iter().map(|a| &a.person).collect::<Vec<_>>(),
                "quorum": e.map(|e| e.quorum),
                "approved_by_me": r.approvals.iter().any(|a| a.person == person),
                "expires": r.expires,
                "delivered": r.delivered,
                "service_account": r.service_account,
            })
        })
        .collect();
    Json(out).into_response()
}

#[derive(Deserialize)]
struct Narrow {
    ttl: Option<String>,
}

async fn approve_start(
    State(st): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(body): Json<Narrow>,
) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    let r = match st.s.request(&id).await {
        Ok(Some(r)) if r.status == Status::Pending => r,
        Ok(_) => return bad("no pending request"),
        Err(e) => return err(StatusCode::SERVICE_UNAVAILABLE, e),
    };
    if !st.s.catalogue.may_approve(&person, &r.grant.entitlement) {
        return err(StatusCode::FORBIDDEN, "you may not approve this");
    }
    let ttl = match body.ttl.filter(|t| !t.trim().is_empty()) {
        Some(t) => match humantime::parse_duration(t.trim()) {
            Ok(d) => Some(d),
            Err(e) => return bad(e),
        },
        None => None,
    };
    let grant = match st.s.narrowed(&r, ttl, None) {
        Ok(g) => g,
        Err(e) => return bad(e),
    };
    act_start(&st, person, Action::Approve { request: id, grant }).await
}

async fn act_start(st: &AppState, person: String, action: Action) -> Response {
    match passkey_challenge(st, &person).await {
        Ok((options, state)) => {
            let summary = match &action {
                Action::Approve { grant, .. } => json!({ "grant": grant, "grant_hash": grant.hash() }),
                Action::Link { entitlements, .. } => json!({ "link": entitlements }),
            };
            let cid = st.sessions.begin(Ceremony::Act { person, state, action }).await;
            Json(json!({ "ceremony": cid, "options": options, "summary": summary })).into_response()
        }
        Err(r) => r,
    }
}

async fn act_finish(State(st): State<AppState>, headers: HeaderMap, Json(b): Json<AssertionFinish>) -> Response {
    let session_person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    let Some(Ceremony::Act { person, state, action }) = st.sessions.ceremonies.lock().await.remove(&b.ceremony) else {
        return bad("no such ceremony");
    };
    if person != session_person {
        return err(StatusCode::FORBIDDEN, "ceremony of another person");
    }
    if let Err(r) = verify(&st, &person, &state, &b.credential).await {
        return r;
    }
    match action {
        Action::Approve { request, grant } => match st.s.approve(&request, &person, grant).await {
            Ok(r) => Json(json!({ "status": r.status })).into_response(),
            Err(e) => bad(e),
        },
        Action::Link {
            entitlements,
            max_requests,
            valid,
        } => match st.s.create_link(&person, entitlements, max_requests, valid).await {
            Ok(secret) => Json(json!({ "url": format!("{}/l/{secret}", st.s.settings.origin()) })).into_response(),
            Err(e) => bad(e),
        },
    }
}

async fn deny(State(st): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    match st.s.deny(&id, &person).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => bad(e),
    }
}

async fn revoke(State(st): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    match st.s.revoke(&id, &person).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => bad(e),
    }
}

// ---- links

async fn links(State(st): State<AppState>, headers: HeaderMap) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    match st.s.links().await {
        Ok(ls) => Json(
            ls.into_iter()
                .filter(|l| l.entitlements.iter().any(|e| st.s.catalogue.may_approve(&person, e)))
                .map(|l| {
                    json!({
                        "id": l.id, "created_by": l.created_by, "created": l.created, "expires": l.expires,
                        "entitlements": l.entitlements, "max_requests": l.max_requests, "used": l.used,
                        "usable": l.usable(now()),
                    })
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(e) => err(StatusCode::SERVICE_UNAVAILABLE, e),
    }
}

#[derive(Deserialize)]
struct NewLink {
    entitlements: Vec<String>,
    #[serde(default = "one")]
    max_requests: u32,
    #[serde(default = "fifteen")]
    valid: String,
}

fn one() -> u32 {
    1
}

fn fifteen() -> String {
    "15m".into()
}

async fn link_start(State(st): State<AppState>, headers: HeaderMap, Json(b): Json<NewLink>) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    let valid = match humantime::parse_duration(b.valid.trim()) {
        Ok(d) => d,
        Err(e) => return bad(e),
    };
    for e in &b.entitlements {
        if !st.s.catalogue.may_approve(&person, e) {
            return err(StatusCode::FORBIDDEN, format!("you may not grant {e}"));
        }
    }
    act_start(
        &st,
        person,
        Action::Link {
            entitlements: b.entitlements,
            max_requests: b.max_requests,
            valid,
        },
    )
    .await
}

async fn link_revoke(State(st): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    match st.s.revoke_link(&id, &person).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        Err(e) => bad(e),
    }
}
