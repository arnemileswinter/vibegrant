//! The approvers' app: passkey sign-in, pending requests, approve/deny, links, grants, push subscription.

use std::{
    collections::HashMap,
    net::IpAddr,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, FromRequest, Path, State},
    http::{HeaderMap, StatusCode, header},
    middleware,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use tokio::sync::Mutex;
use webauthn_rs::prelude::{
    AuthenticationResult, PasskeyAuthentication, PasskeyRegistration, PublicKeyCredential, RegisterPublicKeyCredential,
};

use crate::{
    bao::{EngineFault, MintFailed},
    guard::{self, Source},
    model::{Evidence, Grant, PushSubscription, Status, now, random_token, sha256_hex},
    push,
    state::{MAX_PUSH, PENDING_SECS, Refusal, RevocationPending, Shared, event, person_uuid},
};

const SESSION_SECS: u64 = 12 * 3600;
const COOKIE: &str = "vibegrant_session";
/// A passkey step must be finished within this time of its start. What it approves was fixed at the start,
/// so it must not be held back for long.
const CEREMONY: Duration = Duration::from_secs(300);
/// Sign-in and enrolment ceremonies in flight per person and source address. Starting one needs no session,
/// so there is a bound; beyond it only the oldest of the same person from the same source gives way. A
/// caller elsewhere who starts sign-ins under a person's name cannot push out the one that person is in.
const STARTS_PER_PERSON: usize = 16;
/// Sign-in and enrolment ceremonies in flight in total. Each start already costs its source a rate-limit
/// token; this bounds the memory whatever the number of sources. Beyond it the source that holds the most
/// gives up its oldest, so a source with one sign-in open is the last to lose it.
const STARTS_IN_ALL: usize = 4096;
/// Step-up ceremonies in flight per signed-in person.
const ACTS_PER_PERSON: usize = 4;
/// How often a session is checked against the person's passkeys.
const SESSION_CHECK_SECS: u64 = 60;
/// No call to the app carries more than a passkey answer.
const MAX_BODY: usize = 64 * 1024;

/// A signed-in session. It belongs to the passkey it was opened with and ends when that passkey is removed.
struct Session {
    person: String,
    until: u64,
    cred: Vec<u8>,
    /// When the passkey was last seen in the person's record.
    checked: u64,
}

struct InFlight {
    ceremony: Ceremony,
    at: Instant,
    /// The enrolment code a registration was started with; it is spent when the passkey is stored.
    code: Option<String>,
    /// Where a ceremony without a session was started from, as the rate limits see a source.
    source: Option<IpAddr>,
}

/// Ceremonies in flight and signed-in sessions; both live only in memory.
#[derive(Default)]
pub struct Sessions {
    sessions: Mutex<HashMap<String, Session>>,
    /// Sign-in and enrolment ceremonies, started without a session.
    ceremonies: Mutex<HashMap<String, InFlight>>,
    /// Step-up ceremonies of signed-in persons, kept apart: nothing a caller without a session does can
    /// reach them.
    acts: Mutex<HashMap<String, InFlight>>,
}

impl Sessions {
    /// Stores the step-up ceremony of a signed-in person.
    async fn begin(&self, c: Ceremony) -> String {
        self.begin_with(c, None, None).await
    }

    /// Stores a ceremony. Expired ones are dropped. The store stays bounded per person, and room is made
    /// from the same person's own oldest ceremonies; for the ceremonies that need no session, from those
    /// that were started from the same `source`, and at the bound for all of them from the source that
    /// holds the most.
    async fn begin_with(&self, c: Ceremony, code: Option<String>, source: Option<IpAddr>) -> String {
        let id = random_token(16);
        let source = source.map(guard::source_key);
        let (map, most, in_all) = match c {
            Ceremony::Act { .. } => (&self.acts, ACTS_PER_PERSON, usize::MAX),
            _ => (&self.ceremonies, STARTS_PER_PERSON, STARTS_IN_ALL),
        };
        let mut m = map.lock().await;
        let at = Instant::now();
        m.retain(|_, f| at.duration_since(f.at) < CEREMONY);
        let mut own: Vec<(Instant, String)> = m
            .iter()
            .filter(|(_, f)| f.ceremony.person() == c.person() && f.source == source)
            .map(|(k, f)| (f.at, k.clone()))
            .collect();
        if own.len() >= most {
            own.sort();
            for (_, k) in own.iter().take(own.len() + 1 - most) {
                m.remove(k);
            }
        }
        while m.len() >= in_all {
            let mut held: HashMap<Option<IpAddr>, usize> = HashMap::new();
            for f in m.values() {
                *held.entry(f.source).or_default() += 1;
            }
            let Some(oldest) = m
                .iter()
                .max_by_key(|(_, f)| (held[&f.source], std::cmp::Reverse(f.at)))
                .map(|(k, _)| k.clone())
            else {
                break;
            };
            m.remove(&oldest);
        }
        m.insert(
            id.clone(),
            InFlight {
                ceremony: c,
                at,
                code,
                source,
            },
        );
        id
    }

    /// Takes a ceremony out, so it can be finished once; an expired one is gone.
    async fn take(&self, id: &str, act: bool) -> Option<InFlight> {
        let map = if act { &self.acts } else { &self.ceremonies };
        map.lock().await.remove(id).filter(|f| f.at.elapsed() < CEREMONY)
    }

    /// Forgets expired sessions and ceremonies; they would otherwise stay until their ID is presented again.
    pub async fn sweep(&self) {
        let t = now();
        self.sessions.lock().await.retain(|_, s| s.until > t);
        for map in [&self.ceremonies, &self.acts] {
            map.lock().await.retain(|_, f| f.at.elapsed() < CEREMONY);
        }
    }
}

#[cfg(test)]
impl Sessions {
    /// As if `by` had passed since every ceremony in flight began.
    pub(crate) async fn age_ceremonies(&self, by: Duration) {
        for map in [&self.ceremonies, &self.acts] {
            for f in map.lock().await.values_mut() {
                f.at = f.at.checked_sub(by).expect("the clock is far enough from its start");
            }
        }
    }

    /// As if every session's passkey had last been checked long ago.
    pub(crate) async fn make_checks_due(&self) {
        for s in self.sessions.lock().await.values_mut() {
            s.checked = 0;
        }
    }

    pub(crate) async fn ceremonies_in_flight(&self) -> usize {
        self.ceremonies.lock().await.len() + self.acts.lock().await.len()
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
        /// The challenge of this ceremony, kept with the approval it leads to.
        challenge: String,
    },
}

impl Ceremony {
    fn person(&self) -> &str {
        match self {
            Ceremony::Enrol { person, .. } | Ceremony::Login { person, .. } | Ceremony::Act { person, .. } => person,
        }
    }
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

pub fn routes(s: Shared, sessions: Arc<Sessions>) -> Router {
    let origin: Arc<str> = s.settings.web_origin().into();
    let root = s.settings.root();
    let page = axum::body::Bytes::from(page(&root));
    let st = AppState { s, sessions };
    let home = root.clone();
    // Under a path (`/vibegrant/`), the nested "/" answers `/vibegrant` only; the form with the slash at the
    // end gets a route of its own.
    let slash = (root != "/").then(|| (root.clone(), root.clone()));
    let router = Router::new()
        // The page lives at `<root>app/`; its files are named relative to that.
        // A person who types only the name of the host gets the app, not an empty page. This route is part
        // of the app, so with VG_APP_LISTEN it answers on the app's listener only: the listener for agents
        // stays silent at its root.
        .route(
            "/",
            get(move || async move { Redirect::temporary(&format!("{home}app/")) }),
        )
        .route(
            "/app",
            get(move || async move { Redirect::temporary(&format!("{root}app/")) }),
        )
        .route(
            "/app/",
            get(move || async move { asset("text/html; charset=utf-8", page) }),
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
        .route(
            "/app/app.css",
            get(|| async { asset("text/css; charset=utf-8", include_str!("../app/app.css")) }),
        )
        .route(
            "/app/icon.svg",
            get(|| async { asset("image/svg+xml", include_str!("../app/icon.svg")) }),
        )
        .route(
            "/app/icon-192.png",
            get(|| async { asset("image/png", include_bytes!("../app/icon-192.png").as_slice()) }),
        )
        .route(
            "/app/icon-512.png",
            get(|| async { asset("image/png", include_bytes!("../app/icon-512.png").as_slice()) }),
        )
        .route("/app/api/enrol/start", post(enrol_start))
        .route("/app/api/enrol/finish", post(enrol_finish))
        .route("/app/api/login/start", post(login_start))
        .route("/app/api/login/finish", post(login_finish))
        .route("/app/api/logout", post(logout))
        .route("/app/api/me", get(me))
        .route(
            "/app/api/push",
            get(push_list).post(push_subscribe).delete(push_unsubscribe),
        )
        .route("/app/api/health", get(health))
        .route("/app/api/requests", get(requests))
        .route("/app/api/requests/{id}/approve", post(approve_start))
        .route("/app/api/requests/{id}/deny", post(deny))
        .route("/app/api/requests/{id}/revoke", post(revoke))
        .route("/app/api/links", get(links).post(link_start))
        .route("/app/api/links/{id}/revoke", post(link_revoke))
        .route("/app/api/act/finish", post(act_finish));
    let router = match slash {
        Some((at, to)) => router.route(
            &at,
            get(move || async move { Redirect::temporary(&format!("{to}app/")) }),
        ),
        None => router,
    };
    router
        // Every route above, and any added later, is behind the same-origin rule and the size limit.
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .layer(middleware::from_fn(guard::whole_body::<MAX_BODY>))
        .layer(middleware::from_fn_with_state(origin, guard::same_origin))
        .with_state(st)
}

fn asset(ct: &'static str, body: impl IntoResponse) -> Response {
    (
        [
            (header::CONTENT_TYPE, ct),
            (header::CACHE_CONTROL, "no-cache"),
            (header::HeaderName::from_static("content-security-policy"), "default-src 'self'; style-src 'self'; connect-src 'self'; img-src 'self' data:; frame-ancestors 'none'; base-uri 'none'; form-action 'none'; object-src 'none'"),
        ],
        body,
    )
        .into_response()
}

/// The page of the app with the public root written into it. The app reads the root from the one `meta` tag
/// and builds every address from it. The addresses of the page's own files are written out in full, so they
/// load whether or not the page was asked for with a slash at its end. The root comes from the
/// configuration, never from a request.
fn page(root: &str) -> String {
    let root = root
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;");
    include_str!("../app/index.html")
        .replace(
            r#"<meta name="vibegrant-root" content="">"#,
            &format!(r#"<meta name="vibegrant-root" content="{root}">"#),
        )
        .replace(r#"="./"#, &format!(r#"="{root}app/"#))
}

/// The session cookie, sent only to the app: its path is `<root>app`.
fn session_cookie(root: &str, value: &str, max_age: u64) -> String {
    format!("{COOKIE}={value}; Path={root}app; HttpOnly; Secure; SameSite=Strict; Max-Age={max_age}")
}

// ---- errors
//
// Every error answer is `{"error": <text for a person>, "code": <stable word for the app>}`. Codes:
// not_signed_in (401), forbidden (403), bad_origin (403, from guard), passkey_failed (403),
// invalid_input (400), ceremony_expired (400), not_found (404), conflict (409), rate_limited (429),
// storage_unavailable (503), mint_failed (500), mint_unanswered (500). One success answer also carries a
// code: revocation_pending (202).

fn fail(status: StatusCode, code: &str, text: impl std::fmt::Display) -> Response {
    (status, Json(json!({ "error": text.to_string(), "code": code }))).into_response()
}

fn invalid(text: impl std::fmt::Display) -> Response {
    fail(StatusCode::BAD_REQUEST, "invalid_input", text)
}

fn no_ceremony() -> Response {
    fail(StatusCode::BAD_REQUEST, "ceremony_expired", "no such ceremony")
}

/// An internal failure: the caller gets a fixed text and a reference, the log gets the error under that
/// reference. OpenBao's address, paths and error texts never leave the process this way.
fn internal(e: impl std::fmt::Display) -> Response {
    let reference = random_token(6);
    tracing::error!(reference, error = %e, "app API: internal failure");
    (
        StatusCode::SERVICE_UNAVAILABLE,
        Json(json!({ "error": "temporarily unavailable", "code": "storage_unavailable", "ref": reference })),
    )
        .into_response()
}

/// OpenBao was reached and vibegrant holds no access from it. Not a 503: the storage works, and the app
/// treats a 503 as storage that is down.
fn mint_failed(e: &anyhow::Error, f: &MintFailed) -> Response {
    let reference = random_token(6);
    tracing::error!(reference, error = %format!("{e:#}"), "app API: the access could not be created");
    let (text, code) = match f.fault {
        EngineFault::Unanswered => ("no answer whether the access was created", "mint_unanswered"),
        _ => ("the access could not be created", "mint_failed"),
    };
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({ "error": text, "code": code, "ref": reference })),
    )
        .into_response()
}

/// An error from `State`: a refusal goes to the caller with its own text, anything else is internal.
fn refused(e: anyhow::Error) -> Response {
    if let Some(f) = e.downcast_ref::<MintFailed>() {
        return mint_failed(&e, f);
    }
    match e.downcast_ref::<Refusal>() {
        Some(r) => {
            let status = match r.code {
                "forbidden" => StatusCode::FORBIDDEN,
                "not_found" => StatusCode::NOT_FOUND,
                "conflict" => StatusCode::CONFLICT,
                _ => StatusCode::BAD_REQUEST,
            };
            fail(status, r.code, &r.text)
        }
        None => internal(format!("{e:#}")),
    }
}

fn limited(st: &AppState, source: std::net::IpAddr, person: &str) -> Option<Response> {
    let after = st.s.limits.signin(source, person).err()?;
    crate::metrics::global().rate_limited(crate::metrics::Route::Signin);
    let mut r = fail(
        StatusCode::TOO_MANY_REQUESTS,
        "rate_limited",
        "too many attempts; wait a moment and try again",
    );
    if let Ok(v) = header::HeaderValue::from_str(&after.to_string()) {
        r.headers_mut().insert(header::RETRY_AFTER, v);
    }
    Some(r)
}

/// A JSON body. Like `Json` it insists on `Content-Type: application/json`, which a cross-site form cannot
/// send; unlike `Json` it answers a bad body in the app's own error shape.
struct Input<T>(T);

impl<S: Send + Sync, T: DeserializeOwned> FromRequest<S> for Input<T> {
    type Rejection = Response;

    async fn from_request(req: axum::extract::Request, s: &S) -> Result<Self, Response> {
        match Json::<T>::from_request(req, s).await {
            Ok(Json(t)) => Ok(Input(t)),
            Err(_) => Err(invalid("the request body is not what this route expects")),
        }
    }
}

// ---- sessions

async fn signed_in(st: &AppState, headers: &HeaderMap) -> Result<String, Response> {
    let unauthorized = || fail(StatusCode::UNAUTHORIZED, "not_signed_in", "sign in");
    // A browser can hold several cookies of this name: another host of the same domain, or a page reached
    // without TLS, can set one for a wider domain or a longer path, and that one is sent first. Such a
    // cookie must not stand in front of the session the server gave out.
    let sent: Vec<&str> = headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|c| c.trim().strip_prefix(COOKIE)?.strip_prefix('='))
        .collect();
    let (id, person, cred, due) = {
        let sessions = st.sessions.sessions.lock().await;
        let t = now();
        sent.iter()
            .find_map(|id| {
                let s = sessions.get(*id).filter(|s| s.until > t)?;
                Some((
                    (*id).to_owned(),
                    s.person.clone(),
                    s.cred.clone(),
                    s.checked + SESSION_CHECK_SECS <= t,
                ))
            })
            .ok_or_else(unauthorized)?
    };
    if due {
        match st.s.person(&person).await {
            Ok(p) => {
                let mut sessions = st.sessions.sessions.lock().await;
                if p.passkeys.iter().any(|k| {
                    let id: &[u8] = k.cred_id().as_ref();
                    id == cred
                }) {
                    if let Some(s) = sessions.get_mut(&id) {
                        s.checked = now();
                    }
                } else {
                    // The passkey was removed (a lost phone): what was signed in with it ends with it.
                    sessions.remove(&id);
                    event!("session_ended", person = person, reason = "passkey_removed");
                    return Err(unauthorized());
                }
            }
            // OpenBao does not answer. The session stays for now: revoking a grant must work exactly then,
            // and nothing else a session can do works without OpenBao.
            Err(e) => tracing::warn!(person, error = %format!("{e:#}"), "session not re-checked"),
        }
    }
    Ok(person)
}

async fn start_session(st: &AppState, person: &str, cred: &[u8]) -> Response {
    let id = random_token(32);
    st.sessions.sessions.lock().await.insert(
        id.clone(),
        Session {
            person: person.to_owned(),
            until: now() + SESSION_SECS,
            cred: cred.to_vec(),
            checked: now(),
        },
    );
    let cookie = session_cookie(&st.s.settings.root(), &id, SESSION_SECS);
    ([(header::SET_COOKIE, cookie)], Json(json!({ "person": person }))).into_response()
}

// ---- enrolment

#[derive(Deserialize)]
struct EnrolStart {
    person: String,
    code: String,
}

async fn enrol_start(State(st): State<AppState>, Source(source): Source, Input(b): Input<EnrolStart>) -> Response {
    if let Some(r) = limited(&st, source, &b.person) {
        return r;
    }
    let wrong = || fail(StatusCode::FORBIDDEN, "forbidden", "unknown person or code");
    // The catalogue first: a name that is not in it never becomes part of a storage path.
    if !st.s.known(&b.person) {
        return wrong();
    }
    let code = b.code.trim().to_owned();
    match st.s.take_enrolment(&b.person, &code).await {
        Ok(true) => {}
        Ok(false) => return wrong(),
        Err(e) => return internal(format!("{e:#}")),
    }
    let existing = match st.s.person(&b.person).await {
        Ok(p) => p.passkeys,
        Err(e) => return internal(format!("{e:#}")),
    };
    let exclude: Vec<_> = existing.iter().map(|k| k.cred_id().clone()).collect();
    match st
        .s
        .webauthn
        .start_passkey_registration(person_uuid(&b.person), &b.person, &b.person, Some(exclude))
    {
        Ok((options, state)) => {
            let ceremony = Ceremony::Enrol {
                person: b.person,
                state,
            };
            // The code is not spent yet: a cancelled passkey prompt must not cost the person their code.
            let cid = st.sessions.begin_with(ceremony, Some(code), Some(source)).await;
            Json(json!({ "ceremony": cid, "options": options })).into_response()
        }
        Err(e) => internal(e),
    }
}

#[derive(Deserialize)]
struct EnrolFinish {
    ceremony: String,
    credential: RegisterPublicKeyCredential,
}

async fn enrol_finish(State(st): State<AppState>, Input(b): Input<EnrolFinish>) -> Response {
    let Some(InFlight {
        ceremony: Ceremony::Enrol { person, state },
        code: Some(code),
        ..
    }) = st.sessions.take(&b.ceremony, false).await
    else {
        return no_ceremony();
    };
    let pk = match st.s.webauthn.finish_passkey_registration(&b.credential, &state) {
        Ok(pk) => pk,
        Err(e) => {
            tracing::warn!(person, error = %e, "passkey registration refused");
            return fail(StatusCode::FORBIDDEN, "passkey_failed", "the passkey was not accepted");
        }
    };
    // Now the code is spent, and only one of several ceremonies started with it gets this far.
    let enrolment = match st.s.claim_enrolment(&person, &code).await {
        Ok(Some(e)) => e,
        Ok(None) => return fail(StatusCode::FORBIDDEN, "forbidden", "unknown person or code"),
        Err(e) => return internal(format!("{e:#}")),
    };
    let cred: Vec<u8> = pk.cred_id().as_ref().to_vec();
    match st.s.add_passkey(&person, pk).await {
        Ok(()) => {
            st.s.end_enrolment(&person, None).await;
            start_session(&st, &person, &cred).await
        }
        Err(e) => {
            st.s.end_enrolment(&person, Some(enrolment)).await;
            internal(format!("{e:#}"))
        }
    }
}

// ---- sign-in

#[derive(Deserialize)]
struct LoginStart {
    person: String,
}

/// The options for a passkey assertion by `person`, as JSON, and the state to verify the answer with.
/// Without state the options are a decoy: the name is unknown or has no passkey. A decoy has the same shape
/// as the real thing and stable credential IDs, so that this step does not tell who is enrolled.
async fn passkey_challenge(st: &AppState, person: &str) -> Result<(Value, Option<PasskeyAuthentication>), Response> {
    // The catalogue first: a name that is not in it never becomes part of a storage path.
    let keys = if st.s.known(person) {
        st.s.person(person)
            .await
            .map_err(|e| internal(format!("{e:#}")))?
            .passkeys
    } else {
        vec![]
    };
    let (options, state) = st.s.webauthn.start_passkey_authentication(&keys).map_err(internal)?;
    let mut options = serde_json::to_value(options).map_err(internal)?;
    if keys.is_empty() {
        let decoys: Vec<Value> =
            st.s.decoy_credentials(person)
                .iter()
                .map(|id| {
                    let id: &[u8] = id.as_ref();
                    json!({ "type": "public-key", "id": B64.encode(id) })
                })
                .collect();
        options["publicKey"]["allowCredentials"] = Value::Array(decoys);
        return Ok((options, None));
    }
    Ok((options, Some(state)))
}

async fn login_start(State(st): State<AppState>, Source(source): Source, Input(b): Input<LoginStart>) -> Response {
    if let Some(r) = limited(&st, source, &b.person) {
        return r;
    }
    match passkey_challenge(&st, &b.person).await {
        Ok((options, Some(state))) => {
            let ceremony = Ceremony::Login {
                person: b.person,
                state,
            };
            let cid = st.sessions.begin_with(ceremony, None, Some(source)).await;
            Json(json!({ "ceremony": cid, "options": options })).into_response()
        }
        // Nobody can finish this one; it looks like any other.
        Ok((options, None)) => Json(json!({ "ceremony": random_token(16), "options": options })).into_response(),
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
) -> Result<AuthenticationResult, Response> {
    let res = st.s.webauthn.finish_passkey_authentication(cred, state).map_err(|e| {
        tracing::warn!(person, error = %e, "passkey assertion refused");
        fail(
            StatusCode::FORBIDDEN,
            "passkey_failed",
            "the passkey answer was not accepted",
        )
    })?;
    if !res.user_verified() {
        return Err(fail(
            StatusCode::FORBIDDEN,
            "passkey_failed",
            "user verification is required",
        ));
    }
    if res.needs_update() {
        // The counter is how a cloned passkey shows; an answer whose counter cannot be stored is not used.
        st.s.update_person(person, |p| {
            for k in p.passkeys.iter_mut() {
                k.update_credential(&res);
            }
            Ok(())
        })
        .await
        .map_err(|e| internal(format!("{e:#}")))?;
    }
    Ok(res)
}

async fn login_finish(State(st): State<AppState>, Input(b): Input<AssertionFinish>) -> Response {
    let Some(InFlight {
        ceremony: Ceremony::Login { person, state },
        ..
    }) = st.sessions.take(&b.ceremony, false).await
    else {
        return no_ceremony();
    };
    let res = match verify(&st, &person, &state, &b.credential).await {
        Ok(r) => r,
        Err(r) => {
            crate::metrics::global().signin_failed();
            return r;
        }
    };
    event!("signed_in", person = person);
    start_session(&st, &person, res.cred_id().as_ref()).await
}

async fn logout(State(st): State<AppState>, headers: HeaderMap) -> Response {
    if let Ok(person) = signed_in(&st, &headers).await {
        st.sessions.sessions.lock().await.retain(|_, s| s.person != person);
    }
    let cookie = session_cookie(&st.s.settings.root(), "", 0);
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

// ---- push subscriptions

/// What stands for a subscription in the app: not the endpoint, which is a capability to notify.
fn push_id(endpoint: &str) -> String {
    sha256_hex(endpoint.as_bytes())[..16].to_owned()
}

#[derive(Deserialize)]
struct NewPush {
    endpoint: String,
    p256dh: String,
    auth: String,
}

async fn push_subscribe(State(st): State<AppState>, headers: HeaderMap, Input(b): Input<NewPush>) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    let sub = PushSubscription {
        endpoint: b.endpoint,
        p256dh: b.p256dh,
        auth: b.auth,
        added: now(),
    };
    // vibegrant will POST to this address from inside the cluster network: only real push services.
    if let Err(e) = push::check_subscription(&sub, &st.s.settings.push_hosts) {
        return invalid(e);
    }
    let stored =
        st.s.update_person(&person, |p| {
            if let Some(known) = p.push.iter_mut().find(|s| s.endpoint == sub.endpoint) {
                known.p256dh = sub.p256dh.clone();
                known.auth = sub.auth.clone();
            } else if p.push.len() >= MAX_PUSH {
                return Err(Refusal {
                    code: "conflict",
                    text: format!("notifications are on for {MAX_PUSH} devices already; turn one off first"),
                }
                .into());
            } else {
                p.push.push(sub.clone());
            }
            Ok(())
        })
        .await;
    match stored {
        Ok(()) => {
            event!(
                "push_subscribed",
                person = person,
                subscription = push_id(&sub.endpoint)
            );
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => refused(e),
    }
}

/// The devices that get this person's notifications, so that one that should not is seen and can be removed.
async fn push_list(State(st): State<AppState>, headers: HeaderMap) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    match st.s.person(&person).await {
        Ok(p) => Json(
            p.push
                .iter()
                .map(|s| {
                    let host = url::Url::parse(&s.endpoint)
                        .ok()
                        .and_then(|u| u.host_str().map(str::to_owned));
                    json!({ "id": push_id(&s.endpoint), "service": host, "added": s.added })
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(e) => internal(format!("{e:#}")),
    }
}

#[derive(Deserialize)]
struct PushEndpoint {
    /// This device's own subscription, by its endpoint; or any of the person's, by the `id` from the list.
    endpoint: Option<String>,
    id: Option<String>,
}

/// Turns notifications off for one device: forgets the signed-in person's subscription.
async fn push_unsubscribe(State(st): State<AppState>, headers: HeaderMap, Input(b): Input<PushEndpoint>) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    let removed =
        st.s.update_person(&person, |p| {
            let before = p.push.len();
            p.push.retain(|s| {
                b.endpoint.as_deref() != Some(s.endpoint.as_str())
                    && b.id.as_deref() != Some(push_id(&s.endpoint).as_str())
            });
            Ok(before - p.push.len())
        })
        .await;
    match removed {
        Ok(n) => {
            if n > 0 {
                event!("push_unsubscribed", person = person, subscriptions = n);
            }
            StatusCode::NO_CONTENT.into_response()
        }
        Err(e) => refused(e),
    }
}

/// What this instance last saw when it asked OpenBao to create or remove access: `minting` is set while
/// the last answer was that the cluster refuses the engine's credential. Nothing of OpenBao's own text.
async fn health(State(st): State<AppState>, headers: HeaderMap) -> Response {
    if let Err(r) = signed_in(&st, &headers).await {
        return r;
    }
    let minting =
        st.s.engine_refused()
            .map(|(first, last)| json!({ "failing_since": first, "last_failed": last }));
    Json(json!({ "minting": minting })).into_response()
}

// ---- requests

async fn requests(State(st): State<AppState>, headers: HeaderMap) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    let all = match st.s.requests().await {
        Ok(r) => r,
        Err(e) => return internal(format!("{e:#}")),
    };
    let out: Vec<Value> = all
        .into_iter()
        .filter(|r| st.s.catalogue.may_approve(&person, &r.grant.entitlement))
        .map(|r| {
            let e = st.s.catalogue.entitlements.get(&r.grant.entitlement);
            json!({
                "id": r.id,
                "link": r.link,
                "status": r.status,
                "created": r.created,
                "entitlement": r.grant.entitlement,
                "description": e.map(|e| e.description.clone()),
                "permissions": e.map(|e| e.permissions.clone()),
                "marks": e.map(|e| e.marks.clone()),
                "cluster_wide": e.map(|e| e.cluster_wide),
                "namespace": r.grant.namespace,
                "ttl_seconds": r.grant.ttl_secs,
                "asked_ttl_seconds": r.asked_ttl_secs,
                "reason": r.reason,
                "key_fingerprint": r.grant.key_fingerprint,
                "approvals": r.approvals.iter().map(|a| &a.person).collect::<Vec<_>>(),
                "approval_times": r.approvals.iter().map(|a| a.at).collect::<Vec<_>>(),
                "quorum": e.map(|e| e.quorum),
                "approvers": st.s.catalogue.approvers_of(&r.grant.entitlement),
                "approved_by_me": r.approvals.iter().any(|a| a.person == person),
                "expires": r.expires,
                "delivered": r.delivered,
                "service_account": r.service_account,
                "denied_by": r.denied_by,
                "denied_reason": r.denied_reason,
                "denied_at": r.denied_at,
                "revoked_by": r.revoked_by,
                "revoked_at": r.revoked_at,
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
    Input(body): Input<Narrow>,
) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    let r = match st.s.request(&id).await {
        Ok(Some(r)) if r.status == Status::Pending && r.created + PENDING_SECS >= now() => r,
        Ok(Some(_)) => return fail(StatusCode::CONFLICT, "conflict", "no pending request"),
        Ok(None) => return fail(StatusCode::NOT_FOUND, "not_found", "no pending request"),
        Err(e) => return internal(format!("{e:#}")),
    };
    if !st.s.catalogue.may_approve(&person, &r.grant.entitlement) {
        return fail(StatusCode::FORBIDDEN, "forbidden", "you may not approve this");
    }
    let ttl = match body.ttl.filter(|t| !t.trim().is_empty()) {
        Some(t) => match humantime::parse_duration(t.trim()) {
            Ok(d) => Some(d),
            // humantime's text names only what is wrong with the duration that was typed.
            Err(e) => return invalid(e),
        },
        None => None,
    };
    let grant = match st.s.narrowed(&r, ttl, None) {
        Ok(g) => g,
        Err(e) => return refused(e),
    };
    act_start(&st, person, Action::Approve { request: r.id, grant }).await
}

async fn act_start(st: &AppState, person: String, action: Action) -> Response {
    match passkey_challenge(st, &person).await {
        Ok((options, Some(state))) => {
            let summary = match &action {
                Action::Approve { grant, .. } => json!({ "grant": grant, "grant_hash": grant.hash() }),
                Action::Link { entitlements, .. } => json!({ "link": entitlements }),
            };
            let challenge = options["publicKey"]["challenge"]
                .as_str()
                .unwrap_or_default()
                .to_owned();
            let ceremony = Ceremony::Act {
                person,
                state,
                action,
                challenge,
            };
            let cid = st.sessions.begin(ceremony).await;
            Json(json!({ "ceremony": cid, "options": options, "summary": summary })).into_response()
        }
        Ok((_, None)) => fail(StatusCode::FORBIDDEN, "forbidden", "no passkey for this person"),
        Err(r) => r,
    }
}

async fn act_finish(State(st): State<AppState>, headers: HeaderMap, Input(b): Input<AssertionFinish>) -> Response {
    let session_person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    let Some(InFlight {
        ceremony:
            Ceremony::Act {
                person,
                state,
                action,
                challenge,
            },
        ..
    }) = st.sessions.take(&b.ceremony, true).await
    else {
        return no_ceremony();
    };
    if person != session_person {
        return fail(StatusCode::FORBIDDEN, "forbidden", "ceremony of another person");
    }
    if let Err(r) = verify(&st, &person, &state, &b.credential).await {
        return r;
    }
    match action {
        Action::Approve { request, grant } => {
            // What was just verified is kept with the approval, for whoever audits it later.
            let c = &b.credential;
            let enc = |d: &[u8]| B64.encode(d);
            let evidence = Evidence {
                credential_id: enc(c.raw_id.as_ref()),
                challenge,
                authenticator_data: enc(c.response.authenticator_data.as_ref()),
                client_data_json: enc(c.response.client_data_json.as_ref()),
                signature: enc(c.response.signature.as_ref()),
            };
            match st.s.approve_with(&request, &person, grant, Some(evidence)).await {
                Ok(r) => Json(json!({ "status": r.status })).into_response(),
                Err(e) => refused(e),
            }
        }
        Action::Link {
            entitlements,
            max_requests,
            valid,
        } => match st.s.create_link(&person, entitlements, max_requests, valid).await {
            Ok(secret) => Json(json!({ "url": format!("{}/l/{secret}", st.s.settings.origin()) })).into_response(),
            Err(e) => refused(e),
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
        Err(e) => refused(e),
    }
}

async fn revoke(State(st): State<AppState>, headers: HeaderMap, Path(id): Path<String>) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    match st.s.revoke(&id, &person).await {
        Ok(()) => StatusCode::NO_CONTENT.into_response(),
        // The part that matters at once is done; the rest is retried until OpenBao has confirmed it.
        Err(e) if e.is::<RevocationPending>() => (
            StatusCode::ACCEPTED,
            Json(json!({ "status": "revoking", "code": "revocation_pending", "detail": e.to_string() })),
        )
            .into_response(),
        Err(e) => refused(e),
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
                        "usable": l.usable(now()), "revoked": l.revoked,
                        "revoked_by": l.revoked_by, "revoked_at": l.revoked_at,
                    })
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(e) => internal(format!("{e:#}")),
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

async fn link_start(State(st): State<AppState>, headers: HeaderMap, Input(b): Input<NewLink>) -> Response {
    let person = match signed_in(&st, &headers).await {
        Ok(p) => p,
        Err(r) => return r,
    };
    let valid = match humantime::parse_duration(b.valid.trim()) {
        Ok(d) => d,
        Err(e) => return invalid(e),
    };
    for e in &b.entitlements {
        if !st.s.catalogue.may_approve(&person, e) {
            return fail(StatusCode::FORBIDDEN, "forbidden", "you may not grant that entitlement");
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
        Err(e) => refused(e),
    }
}

#[cfg(test)]
mod public_root {
    use super::*;

    #[test]
    fn the_page_names_the_public_root_and_its_files_in_full() {
        assert!(
            include_str!("../app/index.html").contains(r#"<meta name="vibegrant-root" content="">"#),
            "app/index.html lost the tag that the server fills in"
        );
        let at_root = page("/");
        assert!(at_root.contains(r#"<meta name="vibegrant-root" content="/">"#));
        assert!(at_root.contains(r#"<script src="/app/app.js">"#) && at_root.contains(r#"href="/app/app.css""#));
        let under = page("/vibegrant/");
        assert!(under.contains(r#"<meta name="vibegrant-root" content="/vibegrant/">"#));
        assert!(under.contains(r#"<script src="/vibegrant/app/app.js">"#));
        assert!(under.contains(r#"href="/vibegrant/app/manifest.webmanifest""#));
        assert!(!under.contains(r#"="./"#), "an address was left relative");
    }

    #[test]
    fn the_root_is_escaped_in_the_page() {
        let p = page("/a&b'c\"d<e>/");
        assert!(p.contains(r#"<meta name="vibegrant-root" content="/a&amp;b&#39;c&quot;d&lt;e&gt;/">"#));
        assert!(p.contains(r#"<script src="/a&amp;b&#39;c&quot;d&lt;e&gt;/app/app.js">"#));
        assert!(!p.contains("b'c") && !p.contains("d<e"));
    }

    #[test]
    fn the_session_cookie_is_for_the_app_under_the_public_root() {
        assert!(session_cookie("/", "x", 60).contains("; Path=/app; "));
        let c = session_cookie("/vibegrant/", "x", 60);
        assert!(c.starts_with("vibegrant_session=x; Path=/vibegrant/app; HttpOnly; Secure; SameSite=Strict"));
    }
}

#[cfg(test)]
mod security_regressions {
    use super::*;

    /// F-07. Starting ceremonies must never discard the ceremonies of others.
    #[tokio::test]
    async fn starting_many_ceremonies_does_not_discard_one_in_flight() {
        let url: webauthn_rs::prelude::Url = "https://grant.example.org".parse().unwrap();
        let w = webauthn_rs::prelude::WebauthnBuilder::new("grant.example.org", &url)
            .unwrap()
            .build()
            .unwrap();
        let start = |name: &str| {
            let (_, state) = w
                .start_passkey_registration(crate::state::person_uuid(name), name, name, None)
                .unwrap();
            Ceremony::Enrol {
                person: name.to_owned(),
                state,
            }
        };
        let sessions = Sessions::default();
        let mine = sessions.begin(start("alice")).await;
        for _ in 0..300 {
            sessions.begin(start("mallory")).await;
        }
        assert!(
            sessions.ceremonies.lock().await.contains_key(&mine),
            "alice's ceremony was discarded by 300 others"
        );
    }

    /// Whoever starts sign-ins under a person's name from elsewhere does not end the sign-in that person is
    /// in; from one source the number in flight stays bounded, and so does the total.
    #[tokio::test]
    async fn sign_ins_started_elsewhere_under_my_name_do_not_discard_mine() {
        let url: webauthn_rs::prelude::Url = "https://grant.example.org".parse().unwrap();
        let w = webauthn_rs::prelude::WebauthnBuilder::new("grant.example.org", &url)
            .unwrap()
            .build()
            .unwrap();
        let start = |name: &str| {
            let (_, state) = w
                .start_passkey_registration(crate::state::person_uuid(name), name, name, None)
                .unwrap();
            Ceremony::Enrol {
                person: name.to_owned(),
                state,
            }
        };
        let at = |a: &str| Some(a.parse::<IpAddr>().unwrap());
        let sessions = Sessions::default();
        let mine = sessions.begin_with(start("alice"), None, at("198.51.100.7")).await;
        for i in 0..300u32 {
            let elsewhere = if i % 2 == 0 { "203.0.113.9" } else { "2001:db8:5::1" };
            sessions.begin_with(start("alice"), None, at(elsewhere)).await;
        }
        let held = sessions.ceremonies.lock().await;
        assert!(
            held.contains_key(&mine),
            "alice's sign-in was discarded by sign-ins started under her name from other addresses"
        );
        assert_eq!(held.len(), 1 + 2 * STARTS_PER_PERSON, "each source keeps its own bound");
        drop(held);

        // Addresses of one IPv6 /64 are one source, as for the rate limits.
        let sessions = Sessions::default();
        for i in 0..40u32 {
            sessions
                .begin_with(start("alice"), None, at(&format!("2001:db8:5:0:{i:x}::1")))
                .await;
        }
        assert_eq!(sessions.ceremonies.lock().await.len(), STARTS_PER_PERSON);

        // Many sources: the total stays bounded, at the cost of the sources that hold the most. The one
        // sign-in of a person, the oldest of all, stays.
        let sessions = Sessions::default();
        let mine = sessions.begin_with(start("alice"), None, at("198.51.100.7")).await;
        for i in 0..(STARTS_IN_ALL as u32 + 50) {
            let source = IpAddr::V4(std::net::Ipv4Addr::from(0x0b00_0000 + i / 2));
            sessions.begin_with(start("alice"), None, Some(source)).await;
        }
        let held = sessions.ceremonies.lock().await;
        assert_eq!(held.len(), STARTS_IN_ALL);
        assert!(
            held.contains_key(&mine),
            "the bound for all discarded the oldest sign-in"
        );
    }
}
