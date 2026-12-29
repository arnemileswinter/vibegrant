//! What operators watch: counters in the OpenMetrics text format and health answers, served on a listener of
//! their own (`VG_METRICS_LISTEN`) and never on a public one. Every label value is a fixed word from this
//! file: no names, keys, IDs, paths or addresses.

use std::{
    sync::{Arc, LazyLock},
    time::{Duration, Instant},
};

use axum::{
    Router,
    extract::State,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use prometheus_client::{
    encoding::EncodeLabelSet,
    metrics::{counter::Counter, family::Family, gauge::Gauge, histogram::Histogram},
    registry::{Registry, Unit},
};
use tokio::sync::Mutex;
use tracing::field::{Field, Visit};

use crate::state::Shared;

/// The audit events that are counted by name; any other kind counts as `other`.
const EVENTS: [&str; 20] = [
    "link_created",
    "link_revoked",
    "request_created",
    "approved",
    "denied",
    "lapsed",
    "expired",
    "minted",
    "delivered",
    "revoke_requested",
    "revoked",
    "stream_cut",
    "refused_ended",
    "signed_in",
    "session_ended",
    "passkey_enrolled",
    "passkey_removed",
    "engine_reset",
    "push_subscribed",
    "push_unsubscribed",
];

/// Why OpenBao did not create an access, in the words of `EngineFault`.
const FAULTS: [&str; 8] = [
    "credential",
    "engine",
    "refused",
    "denied",
    "missing",
    "unanswered",
    "malformed",
    "other",
];

const SECONDS: [f64; 12] = [0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0, 30.0];

/// How long one readiness answer stands for the probes that follow it.
const READY_FOR: Duration = Duration::from_secs(5);
/// How long OpenBao may take to answer a readiness check.
const READY_WITHIN: Duration = Duration::from_secs(3);

#[derive(Clone, Debug, Hash, PartialEq, Eq, EncodeLabelSet)]
struct Event {
    event: &'static str,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, EncodeLabelSet)]
struct MintFailure {
    fault: &'static str,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, EncodeLabelSet)]
struct Proxied {
    code: &'static str,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, EncodeLabelSet)]
struct Call {
    op: &'static str,
    outcome: &'static str,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, EncodeLabelSet)]
struct OfOp {
    op: &'static str,
}

#[derive(Clone, Debug, Hash, PartialEq, Eq, EncodeLabelSet)]
struct Limited {
    route: &'static str,
}

/// What vibegrant asks of OpenBao.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Login,
    KvRead,
    KvWrite,
    KvList,
    KvDelete,
    Mint,
    Revoke,
    EngineReset,
}

impl Op {
    const ALL: [Self; 8] = [
        Self::Login,
        Self::KvRead,
        Self::KvWrite,
        Self::KvList,
        Self::KvDelete,
        Self::Mint,
        Self::Revoke,
        Self::EngineReset,
    ];

    fn word(self) -> &'static str {
        match self {
            Self::Login => "login",
            Self::KvRead => "kv_read",
            Self::KvWrite => "kv_write",
            Self::KvList => "kv_list",
            Self::KvDelete => "kv_delete",
            Self::Mint => "mint",
            Self::Revoke => "revoke",
            Self::EngineReset => "engine_reset",
        }
    }
}

/// How a call to OpenBao went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Ok,
    /// A check-and-set write found the entry changed; the caller starts over.
    Conflict,
    /// 403: vibegrant's token or policy does not allow the call.
    Denied,
    /// Another 4xx: OpenBao refused what was asked.
    Refused,
    /// 5xx: OpenBao, sealed or failing, or the engine behind the call.
    Failed,
    /// No answer.
    Unreachable,
}

impl Outcome {
    const ALL: [Self; 6] = [
        Self::Ok,
        Self::Conflict,
        Self::Denied,
        Self::Refused,
        Self::Failed,
        Self::Unreachable,
    ];

    /// From the status OpenBao answered with; `None` when it did not answer.
    pub fn of(status: Option<u16>) -> Self {
        match status {
            None => Self::Unreachable,
            Some(403) => Self::Denied,
            Some(400..=499) => Self::Refused,
            Some(500..=599) => Self::Failed,
            Some(_) => Self::Ok,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Conflict => "conflict",
            Self::Denied => "denied",
            Self::Refused => "refused",
            Self::Failed => "failed",
            Self::Unreachable => "unreachable",
        }
    }
}

/// The routes with a rate limit.
#[derive(Clone, Copy)]
pub enum Route {
    Link,
    Signin,
}

pub struct Metrics {
    registry: Registry,
    events: Family<Event, Counter>,
    mint_failures: Family<MintFailure, Counter>,
    proxied: Family<Proxied, Counter>,
    openbao: Family<Call, Counter>,
    openbao_seconds: Family<OfOp, Histogram>,
    signin_failures: Counter,
    rate_limited: Family<Limited, Counter>,
    connections: Gauge,
    connections_refused: Counter,
    grants_live: Gauge,
    engine_refused: Gauge,
    revocations_pending: Gauge,
    leases_unrevoked: Gauge,
}

impl Default for Metrics {
    fn default() -> Self {
        let mut registry = Registry::default();
        let events = Family::<Event, Counter>::default();
        let mint_failures = Family::<MintFailure, Counter>::default();
        let proxied = Family::<Proxied, Counter>::default();
        let openbao = Family::<Call, Counter>::default();
        let openbao_seconds = Family::<OfOp, Histogram>::new_with_constructor(|| Histogram::new(SECONDS));
        let signin_failures = Counter::default();
        let rate_limited = Family::<Limited, Counter>::default();
        let connections = Gauge::default();
        let connections_refused = Counter::default();
        let grants_live = Gauge::default();
        let engine_refused = Gauge::default();
        let revocations_pending = Gauge::default();
        let leases_unrevoked = Gauge::default();
        registry.register(
            "vibegrant_mint_failures",
            "Approvals after which OpenBao was reached and did not create the access, by fault",
            mint_failures.clone(),
        );
        registry.register(
            "vibegrant_engine_refused",
            "1 while the cluster refused the credential of OpenBao's Kubernetes engine and nothing has worked since",
            engine_refused.clone(),
        );
        registry.register(
            "vibegrant_revocations_pending",
            "Revocations in force at the proxy that OpenBao has not completed yet",
            revocations_pending.clone(),
        );
        registry.register(
            "vibegrant_leases_unrevoked",
            "Leases of no live grant that OpenBao has not revoked yet",
            leases_unrevoked.clone(),
        );
        registry.register(
            "vibegrant_events",
            "Audit events by kind: links, requests, decisions, mints, deliveries, revocations, sign-ins",
            events.clone(),
        );
        registry.register(
            "vibegrant_proxied_requests",
            "Calls forwarded to the API server, by class of the answer's status (502: no answer)",
            proxied.clone(),
        );
        registry.register(
            "vibegrant_openbao_calls",
            "Calls to OpenBao by operation and outcome",
            openbao.clone(),
        );
        registry.register_with_unit(
            "vibegrant_openbao_call",
            "Time until OpenBao answered, or until the call failed",
            Unit::Seconds,
            openbao_seconds.clone(),
        );
        registry.register(
            "vibegrant_signin_failures",
            "Sign-ins that ended with a passkey answer that was not accepted",
            signin_failures.clone(),
        );
        registry.register(
            "vibegrant_rate_limited",
            "Calls answered 429, by route",
            rate_limited.clone(),
        );
        registry.register(
            "vibegrant_connections",
            "Connections open on the public and the app listener",
            connections.clone(),
        );
        registry.register(
            "vibegrant_connections_refused",
            "Connections closed on arrival because the listener was full",
            connections_refused.clone(),
        );
        registry.register("vibegrant_grants_live", "Grants the proxy serves", grants_live.clone());
        // Every series exists from the start, at zero: an increase from nothing to one is then seen as one.
        for event in EVENTS.into_iter().chain(["other"]) {
            let _ = events.get_or_create(&Event { event });
        }
        for fault in FAULTS {
            let _ = mint_failures.get_or_create(&MintFailure { fault });
        }
        for op in Op::ALL {
            for outcome in Outcome::ALL {
                let _ = openbao.get_or_create(&Call {
                    op: op.word(),
                    outcome: outcome.word(),
                });
            }
        }
        for route in ["link", "signin"] {
            let _ = rate_limited.get_or_create(&Limited { route });
        }
        Self {
            registry,
            events,
            mint_failures,
            proxied,
            openbao,
            openbao_seconds,
            signin_failures,
            rate_limited,
            connections,
            connections_refused,
            grants_live,
            engine_refused,
            revocations_pending,
            leases_unrevoked,
        }
    }
}

impl Metrics {
    /// One audit event: `kind` as `event!` names it, and the one field of it that a count is split by.
    fn event(&self, seen: &Seen) {
        let Seen {
            kind,
            status,
            fault,
            of,
        } = seen;
        if kind == "mint_failed" {
            let fault = FAULTS.iter().find(|f| *f == fault).copied().unwrap_or("other");
            self.mint_failures.get_or_create(&MintFailure { fault }).inc();
            return;
        }
        // A request nobody decided in time is not a grant that reached its end.
        let kind = if kind == "expired" && of == "request" {
            "lapsed"
        } else {
            kind.as_str()
        };
        if kind == "proxied" {
            let code = match status.as_bytes().first() {
                Some(b'1') => "1xx",
                Some(b'2') => "2xx",
                Some(b'3') => "3xx",
                Some(b'4') => "4xx",
                _ => "5xx",
            };
            self.proxied.get_or_create(&Proxied { code }).inc();
            return;
        }
        let event = EVENTS.iter().find(|e| **e == kind).copied().unwrap_or("other");
        self.events.get_or_create(&Event { event }).inc();
    }

    pub fn openbao(&self, op: Op, outcome: Outcome, took: Duration) {
        let op = op.word();
        let outcome = outcome.word();
        self.openbao.get_or_create(&Call { op, outcome }).inc();
        self.openbao_seconds
            .get_or_create(&OfOp { op })
            .observe(took.as_secs_f64());
    }

    pub fn signin_failed(&self) {
        self.signin_failures.inc();
    }

    pub fn rate_limited(&self, route: Route) {
        let route = match route {
            Route::Link => "link",
            Route::Signin => "signin",
        };
        self.rate_limited.get_or_create(&Limited { route }).inc();
    }

    pub fn connection_refused(&self) {
        self.connections_refused.inc();
    }

    /// Counts a connection as open until what is returned is dropped.
    pub fn connection(&self) -> Open {
        self.connections.inc();
        Open(self.connections.clone())
    }

    fn render(&self) -> String {
        let mut text = String::new();
        // Writing into a String does not fail.
        let _ = prometheus_client::encoding::text::encode(&mut text, &self.registry);
        text
    }
}

/// An open connection, for the gauge.
pub struct Open(Gauge);

impl Drop for Open {
    fn drop(&mut self) {
        self.0.dec();
    }
}

/// The metrics of this process.
pub fn global() -> &'static Arc<Metrics> {
    static GLOBAL: LazyLock<Arc<Metrics>> = LazyLock::new(Arc::default);
    &GLOBAL
}

/// Counts the audit events (`event!`) as they are logged, whatever the log level lets through.
pub struct Events(pub Arc<Metrics>);

#[derive(Default)]
struct Seen {
    kind: String,
    status: String,
    fault: String,
    of: String,
}

impl Visit for Seen {
    fn record_str(&mut self, field: &Field, value: &str) {
        match field.name() {
            "event" => self.kind = value.to_owned(),
            "status" => self.status = value.to_owned(),
            "fault" => self.fault = value.to_owned(),
            "of" => self.of = value.to_owned(),
            _ => {}
        }
    }

    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if matches!(field.name(), "event" | "status" | "fault" | "of") {
            self.record_str(field, &format!("{value:?}"));
        }
    }
}

impl Events {
    fn count(&self, event: &tracing::Event<'_>) {
        if event.metadata().target() != "vibegrant::event" {
            return;
        }
        let mut seen = Seen::default();
        event.record(&mut seen);
        self.0.event(&seen);
    }
}

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Events {
    fn on_event(&self, event: &tracing::Event<'_>, _: tracing_subscriber::layer::Context<'_, S>) {
        self.count(event);
    }
}

#[derive(Clone)]
struct Ops {
    s: Shared,
    /// The last readiness answer and when it was given. Probes wait here for a check in progress, so however
    /// often they ask, OpenBao is asked once in `READY_FOR`.
    ready: Arc<Mutex<Option<(Instant, bool)>>>,
}

/// `/metrics`, `/livez` and `/readyz`, for the listener of `VG_METRICS_LISTEN` only.
pub fn routes(s: Shared) -> Router {
    Router::new()
        .route("/metrics", get(scrape))
        .route("/livez", get(|| async { "ok\n" }))
        .route("/readyz", get(ready))
        .with_state(Ops {
            s,
            ready: Arc::default(),
        })
}

async fn scrape(State(o): State<Ops>) -> Response {
    let m = global();
    m.grants_live.set(o.s.live.lock().await.len() as i64);
    m.engine_refused.set(o.s.engine_refused().is_some().into());
    let (unrecorded, unrevoked) = o.s.waiting().await;
    m.revocations_pending.set(unrecorded as i64);
    m.leases_unrevoked.set(unrevoked as i64);
    (
        [(
            header::CONTENT_TYPE,
            "application/openmetrics-text; version=1.0.0; charset=utf-8",
        )],
        m.render(),
    )
        .into_response()
}

/// Ready: OpenBao is reachable and accepts vibegrant's login and a read of its storage.
async fn ready(State(o): State<Ops>) -> Response {
    let mut last = o.ready.lock().await;
    let ok = match *last {
        Some((at, ok)) if at.elapsed() < READY_FOR => ok,
        _ => {
            let ok = match tokio::time::timeout(READY_WITHIN, o.s.bao.ready()).await {
                Ok(Ok(())) => true,
                Ok(Err(e)) => {
                    tracing::warn!(error = %format!("{e:#}"), "not ready");
                    false
                }
                Err(_) => {
                    tracing::warn!("not ready: OpenBao did not answer in time");
                    false
                }
            };
            *last = Some((Instant::now(), ok));
            ok
        }
    };
    if ok {
        "ok\n".into_response()
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, "OpenBao is not available\n").into_response()
    }
}

#[cfg(test)]
mod tests {
    use tracing_subscriber::layer::SubscriberExt;

    use super::*;
    use crate::state::{
        event,
        security_regressions::{ask, setup},
    };

    const UNAUTHORIZED: &str =
        r#"{"errors":["failed to create RoleBinding/ClusterRoleBinding 'x' for y: Unauthorized"]}"#;

    fn line(text: &str, series: &str) -> Option<String> {
        text.lines()
            .find_map(|l| l.strip_prefix(series)?.strip_prefix(' ').map(str::to_owned))
    }

    /// The count of one series in a scrape, 0 when it is not there yet.
    fn count(text: &str, series: &str) -> u64 {
        line(text, series).map_or(0, |v| v.parse().unwrap())
    }

    thread_local! {
        static COUNTED_HERE: std::cell::RefCell<Option<Events>> = const { std::cell::RefCell::new(None) };
    }

    /// Counts the events of the thread that asked for it. One subscriber for the whole test process: a
    /// subscriber per thread would race with the other tests' threads for tracing's cache of who listens.
    struct PerThread;

    impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for PerThread {
        fn on_event(&self, event: &tracing::Event<'_>, _: tracing_subscriber::layer::Context<'_, S>) {
            COUNTED_HERE.with_borrow(|here| {
                if let Some(events) = here {
                    events.count(event);
                }
            });
        }
    }

    #[tokio::test]
    async fn the_audit_events_of_a_grant_are_counted() {
        let m = Arc::new(Metrics::default());
        let _ = tracing::subscriber::set_global_default(tracing_subscriber::registry().with(PerThread));
        COUNTED_HERE.set(Some(Events(m.clone())));
        let (s, mock) = setup().await;
        let secret = s
            .create_link("alice", vec!["read".into()], 2, Duration::from_secs(900))
            .await
            .unwrap();
        let r = s
            .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
            .await
            .unwrap();
        s.approve(&r.id, "alice", r.grant.clone()).await.unwrap();
        s.revoke(&r.id, "alice").await.unwrap();
        let denied = s
            .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
            .await
            .unwrap();
        s.deny(&denied.id, "alice").await.unwrap();
        event!("proxied", request = r.id, method = "GET", path = "/api", status = 200);
        event!("proxied", request = r.id, method = "GET", path = "/api", status = 502);
        event!("something_new", request = r.id);
        event!("expired", request = r.id, of = "request");
        event!("expired", request = r.id, of = "grant");

        // OpenBao answers, and the cluster has refused its engine: no access, and the count says why.
        mock.lock().unwrap().fail_mint = Some((500, UNAUTHORIZED.into()));
        let again = s
            .create_link("alice", vec!["read".into()], 1, Duration::from_secs(900))
            .await
            .unwrap();
        let unminted = s
            .create_request(&again, ask("read", "", Duration::from_secs(3600)))
            .await
            .unwrap();
        assert!(s.approve(&unminted.id, "alice", unminted.grant.clone()).await.is_err());
        tracing::info!(event = "minted", "not an audit event");

        let text = m.render();
        for (event, n) in [
            ("link_created", 2),
            ("request_created", 3),
            ("lapsed", 1),
            ("expired", 1),
            ("approved", 1),
            ("minted", 1),
            ("denied", 1),
            ("revoke_requested", 1),
            ("revoked", 1),
            ("other", 1),
        ] {
            assert_eq!(
                count(&text, &format!(r#"vibegrant_events_total{{event="{event}"}}"#)),
                n,
                "{event}\n{text}"
            );
        }
        assert_eq!(
            count(&text, r#"vibegrant_mint_failures_total{fault="credential"}"#),
            1,
            "{text}"
        );
        assert_eq!(count(&text, r#"vibegrant_mint_failures_total{fault="refused"}"#), 0);
        assert_eq!(count(&text, r#"vibegrant_proxied_requests_total{code="2xx"}"#), 1);
        assert_eq!(count(&text, r#"vibegrant_proxied_requests_total{code="5xx"}"#), 1);
        // Nothing of the grant itself is in a scrape: no person, request, link, key or token.
        let token = "tok-1";
        assert_eq!(mock.lock().unwrap().mints.len(), 1);
        for private in [
            "alice",
            r.id.as_str(),
            secret.as_str(),
            r.grant.key_fingerprint.as_str(),
            token,
            "vibegrant-read",
        ] {
            assert!(!text.contains(private), "{private} is in the scrape");
        }
    }

    #[test]
    fn an_answer_of_openbao_is_one_of_a_few_outcomes() {
        for (status, outcome) in [
            (None, Outcome::Unreachable),
            (Some(200), Outcome::Ok),
            (Some(204), Outcome::Ok),
            (Some(400), Outcome::Refused),
            (Some(403), Outcome::Denied),
            (Some(404), Outcome::Refused),
            (Some(500), Outcome::Failed),
            (Some(503), Outcome::Failed),
        ] {
            assert_eq!(Outcome::of(status), outcome, "{status:?}");
        }
    }

    #[test]
    fn calls_and_connections_show_in_a_scrape() {
        let m = Metrics::default();
        m.openbao(Op::Mint, Outcome::Failed, Duration::from_millis(40));
        m.openbao(Op::KvRead, Outcome::Ok, Duration::from_millis(2));
        m.rate_limited(Route::Link);
        m.signin_failed();
        m.connection_refused();
        let open = m.connection();
        let text = m.render();
        for (series, n) in [
            (r#"vibegrant_openbao_calls_total{op="mint",outcome="failed"}"#, 1),
            (r#"vibegrant_openbao_calls_total{op="kv_read",outcome="ok"}"#, 1),
            (r#"vibegrant_openbao_call_seconds_count{op="mint"}"#, 1),
            (r#"vibegrant_openbao_call_seconds_bucket{le="0.05",op="mint"}"#, 1),
            (r#"vibegrant_openbao_call_seconds_bucket{le="0.025",op="mint"}"#, 0),
            (r#"vibegrant_rate_limited_total{route="link"}"#, 1),
            ("vibegrant_signin_failures_total", 1),
            ("vibegrant_connections_refused_total", 1),
            ("vibegrant_connections", 1),
        ] {
            assert_eq!(line(&text, series), Some(n.to_string()), "{series}\n{text}");
        }
        assert!(text.ends_with("# EOF\n"));
        drop(open);
        assert_eq!(count(&m.render(), "vibegrant_connections"), 0);
    }

    async fn serve(routes: Router) -> String {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(l, routes).await.unwrap() });
        format!("http://{addr}")
    }

    #[tokio::test]
    async fn the_listener_serves_metrics_and_health() {
        let (s, mock) = setup().await;
        let base = serve(routes(s.clone())).await;
        let get = |path: &'static str| reqwest::get(format!("{base}{path}"));

        let live = get("/livez").await.unwrap();
        assert_eq!(
            (live.status().as_u16(), live.text().await.unwrap().as_str()),
            (200, "ok\n")
        );
        assert_eq!(get("/readyz").await.unwrap().status(), 200);

        let scrape = get("/metrics").await.unwrap();
        assert_eq!(scrape.status(), 200);
        assert_eq!(
            scrape.headers()["content-type"],
            "application/openmetrics-text; version=1.0.0; charset=utf-8"
        );
        let text = scrape.text().await.unwrap();
        for gauge in [
            "vibegrant_grants_live",
            "vibegrant_engine_refused",
            "vibegrant_revocations_pending",
            "vibegrant_leases_unrevoked",
        ] {
            assert_eq!(line(&text, gauge), Some("0".into()), "{gauge}\n{text}");
        }
        // The calls of this process to its stand-in for OpenBao, the readiness check among them.
        assert!(count(&text, r#"vibegrant_openbao_calls_total{op="kv_read",outcome="ok"}"#) >= 1);
        assert_eq!(get("/nothing").await.unwrap().status(), 404);

        // A grant, then the cluster refuses the engine: a revocation that OpenBao cannot finish shows.
        let secret = s
            .create_link("alice", vec!["read".into()], 1, Duration::from_secs(900))
            .await
            .unwrap();
        let r = s
            .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
            .await
            .unwrap();
        s.approve(&r.id, "alice", r.grant.clone()).await.unwrap();
        let text = get("/metrics").await.unwrap().text().await.unwrap();
        assert_eq!(line(&text, "vibegrant_grants_live"), Some("1".into()));
        mock.lock().unwrap().fail_revoke = true;
        assert!(s.revoke(&r.id, "alice").await.is_err());
        let text = get("/metrics").await.unwrap().text().await.unwrap();
        for (gauge, n) in [
            ("vibegrant_grants_live", "0"),
            ("vibegrant_engine_refused", "1"),
            ("vibegrant_revocations_pending", "1"),
        ] {
            assert_eq!(line(&text, gauge), Some(n.into()), "{gauge}\n{text}");
        }
        assert!(count(&text, r#"vibegrant_openbao_calls_total{op="revoke",outcome="refused"}"#) >= 1);

        // OpenBao goes away: alive, not ready, and the next scrape says why.
        mock.lock().unwrap().down = true;
        assert_eq!(
            get("/readyz").await.unwrap().status(),
            200,
            "the answer of a moment ago stands"
        );
        let fresh = serve(routes(s.clone())).await;
        let not_ready = reqwest::get(format!("{fresh}/readyz")).await.unwrap();
        assert_eq!(not_ready.status(), 503);
        assert_eq!(not_ready.text().await.unwrap(), "OpenBao is not available\n");
        assert_eq!(reqwest::get(format!("{fresh}/livez")).await.unwrap().status(), 200);
        let text = get("/metrics").await.unwrap().text().await.unwrap();
        assert!(count(&text, r#"vibegrant_openbao_calls_total{op="kv_read",outcome="failed"}"#) >= 1);
    }

    /// The listeners agents and approvers reach serve none of this.
    #[tokio::test]
    async fn the_public_and_the_app_routes_serve_no_metrics_and_no_health() {
        let (s, _mock) = setup().await;
        let public = crate::api::routes()
            .with_state(s.clone())
            .merge(crate::app::routes(s.clone(), Arc::default()))
            .fallback(|| async { StatusCode::NOT_FOUND })
            .into_make_service_with_connect_info::<std::net::SocketAddr>();
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(l, public).await.unwrap() });
        for path in ["/metrics", "/livez", "/readyz", "/app/metrics", "/app/api/metrics"] {
            let r = reqwest::get(format!("http://{addr}{path}")).await.unwrap();
            assert_eq!(r.status(), 404, "{path}");
        }
    }
}
