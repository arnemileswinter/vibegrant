mod api;
mod app;
mod bao;
mod config;
mod ended;
mod guard;
#[cfg(test)]
mod hardening_tests;
mod metrics;
mod model;
mod proxy;
mod push;
mod seal;
mod state;
mod tls;

use std::{net::SocketAddr, sync::Arc, time::Duration};

use anyhow::{Context, Result};
use axum::{Router, http::StatusCode, middleware};
use axum_server::accept::DefaultAcceptor;
use hyper_util::rt::TokioTimer;
use tokio_stream::StreamExt;
use tracing::{error, info};
use tracing_subscriber::{Layer, layer::SubscriberExt, util::SubscriberInitExt};

use crate::config::{Settings, Tls};

/// How long a connection may take to send the headers of a request.
const HEADER_READ: Duration = Duration::from_secs(30);
/// Connections open at once on the listener for metrics and health.
const METRICS_CONNECTIONS: usize = 16;

#[tokio::main]
async fn main() -> Result<()> {
    // The log level filters the log only: the audit events are counted whatever it is.
    let level = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
    tracing_subscriber::registry()
        .with(metrics::Events(metrics::global().clone()))
        .with(
            tracing_subscriber::fmt::layer()
                .json()
                .with_current_span(false)
                .with_filter(level),
        )
        .init();
    // ring needs no C toolchain beyond cc; its lack of post-quantum key exchange is accepted for now.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();

    let settings = Settings::from_env()?;
    let listen: SocketAddr = settings.listen.parse().context("VG_LISTEN")?;
    let app_listen: Option<SocketAddr> = match &settings.app_listen {
        Some(a) => Some(a.parse().context("VG_APP_LISTEN")?),
        None => None,
    };
    let metrics_listen: Option<SocketAddr> = match &settings.metrics_listen {
        Some(a) => Some(a.parse().context("VG_METRICS_LISTEN")?),
        None => None,
    };
    let tls = settings.tls;
    let production = settings.acme_production;
    let https = settings.public_url.scheme() == "https";
    let domain = settings.public_url.host_str().context("public URL host")?.to_owned();
    let connections = settings.max_connections;
    let per_source = settings.max_connections_per_source;
    let root = settings.root();
    let clients = Arc::new(guard::ClientAddr::new(
        &settings.trusted_proxies,
        settings.client_addr_header.as_deref(),
    )?);
    let state = state::State::new(settings).await?;
    let sessions = Arc::new(app::Sessions::default());

    // Metrics and health have a listener of their own, plain HTTP, and none unless one is named. Its routes
    // are part of no other listener.
    if let Some(addr) = metrics_listen {
        let listener = std::net::TcpListener::bind(addr).context("VG_METRICS_LISTEN")?;
        listener.set_nonblocking(true).context("VG_METRICS_LISTEN")?;
        let routes = metrics::routes(state.clone());
        // A scraper and the probes of a kubelet need a handful of connections; no more are kept.
        let acceptor = guard::Capped::new(DefaultAcceptor::new(), METRICS_CONNECTIONS, 0).uncounted();
        let mut server = axum_server::from_tcp(listener).acceptor(acceptor);
        http1_timed(server.http_builder());
        tokio::spawn(async move {
            if let Err(e) = server.serve(routes.into_make_service()).await {
                error!(error = %e, "metrics listener");
            }
        });
    }

    let sweeper = state.clone();
    let swept_sessions = sessions.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(60));
        loop {
            tick.tick().await;
            swept_sessions.sweep().await;
            if let Err(e) = sweeper.sweep().await {
                error!(error = %format!("{e:#}"), "sweep");
            }
        }
    });

    // The same headers on every answer of every listener, and the same rule for whose call it is.
    let harden = |r: Router| {
        let r = r
            .fallback(|| async { StatusCode::NOT_FOUND })
            .layer(middleware::from_fn_with_state(https, guard::headers))
            .layer(middleware::from_fn_with_state(clients.clone(), guard::client_addr));
        under_root(r, &root).into_make_service_with_connect_info::<SocketAddr>()
    };
    let public = Router::new()
        .merge(api::routes().with_state(state.clone()))
        .merge(proxy::routes(state.clone())?);
    let approvers = app::routes(state.clone(), sessions);
    // With VG_APP_LISTEN the app has a listener of its own and is not reachable through the public one.
    let (public, private) = match app_listen {
        Some(addr) => (harden(public), Some((addr, harden(approvers)))),
        None => (harden(public.merge(approvers)), None),
    };

    // One listener: a bounded number of connections, of which one source holds a share at most, and a
    // connection that does not send its request headers in time (the first or, kept alive, the next) is
    // closed. Streams in progress are not timed.
    macro_rules! listener {
        ($addr:expr, $acceptor:expr) => {{
            let mut server = axum_server::bind($addr).acceptor(guard::Capped::new($acceptor, connections, per_source));
            http1_timed(server.http_builder());
            server
        }};
    }

    info!(%listen, ?app_listen, ?metrics_listen, ?tls, "vibegrant listening");
    match tls {
        Tls::Off => {
            if let Some((addr, app)) = private {
                let server = listener!(addr, DefaultAcceptor::new());
                tokio::spawn(async move {
                    if let Err(e) = server.serve(app).await {
                        error!(error = %e, "app listener");
                    }
                });
            }
            listener!(listen, DefaultAcceptor::new()).serve(public).await?;
        }
        Tls::Acme => {
            let bao = Arc::new(bao::Bao::new(&state.settings)?);
            let mut acme = rustls_acme::AcmeConfig::new([domain])
                .cache(tls::BaoCache(bao))
                .directory_lets_encrypt(production)
                .state();
            let rustls_config = acme.default_rustls_config();
            let acceptor = acme.axum_acceptor(rustls_config);
            tokio::spawn(async move {
                while let Some(ev) = acme.next().await {
                    match ev {
                        Ok(ok) => info!(event = ?ok, "acme"),
                        Err(e) => error!(error = %e, "acme"),
                    }
                }
            });
            if let Some((addr, app)) = private {
                // The same certificate: the app must be opened under the public name, which is the
                // passkeys' relying party, also from inside the private network.
                let server = listener!(addr, acceptor.clone());
                tokio::spawn(async move {
                    if let Err(e) = server.serve(app).await {
                        error!(error = %e, "app listener");
                    }
                });
            }
            listener!(listen, acceptor).serve(public).await?;
        }
    }
    Ok(())
}

/// A time limit on the headers of every request. It is one of HTTP/1; `guard::Capped` admits no HTTP/2.
pub(crate) fn http1_timed(builder: &mut hyper_util::server::conn::auto::Builder<hyper_util::rt::TokioExecutor>) {
    builder
        .http1()
        .timer(TokioTimer::new())
        .header_read_timeout(HEADER_READ);
}

/// Serves `routes` at the root and, when the public URL has a path (`root`, for example `/vibegrant/`), under
/// that path as well: a proxy in front may strip the path before it forwards a request, or keep it. The
/// routes, and the layers already on them, see the same paths either way.
fn under_root(routes: Router, root: &str) -> Router {
    match root.trim_end_matches('/') {
        "" => routes,
        path => Router::new().nest(path, routes.clone()).merge(routes),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::security_regressions::setup_with;

    /// The app as `main` serves it for a public URL with a path.
    async fn serve(public_url: &str) -> (String, reqwest::Client) {
        let (s, _mock) = setup_with(|settings| settings.public_url = public_url.parse().unwrap()).await;
        let routes = app::routes(s.clone(), Arc::default())
            .fallback(|| async { StatusCode::NOT_FOUND })
            .layer(middleware::from_fn_with_state(true, guard::headers));
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        let router = under_root(routes, &s.settings.root());
        tokio::spawn(async move { axum::serve(l, router).await.unwrap() });
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap();
        (format!("http://{addr}"), http)
    }

    #[tokio::test]
    async fn the_bare_address_leads_to_the_app() {
        let (base, http) = serve("https://grant.example.org/vibegrant").await;
        for at in ["/", "/vibegrant", "/vibegrant/", "/app", "/vibegrant/app"] {
            let r = http.get(format!("{base}{at}")).send().await.unwrap();
            assert_eq!(r.status(), 307, "{at}");
            assert_eq!(r.headers()["location"], "/vibegrant/app/", "{at}");
        }
        let (base, http) = serve("https://grant.example.org").await;
        let r = http.get(format!("{base}/")).send().await.unwrap();
        assert_eq!(r.status(), 307);
        assert_eq!(r.headers()["location"], "/app/");
        // any other unknown path stays without an answer
        assert_eq!(http.get(format!("{base}/admin")).send().await.unwrap().status(), 404);
    }

    #[tokio::test]
    async fn a_public_path_is_answered_with_and_without_it() {
        let (base, http) = serve("https://grant.example.org/vibegrant").await;
        for prefix in ["", "/vibegrant"] {
            let page = http.get(format!("{base}{prefix}/app/")).send().await.unwrap();
            assert_eq!(page.status(), 200, "{prefix}/app/");
            assert!(page.headers().contains_key("content-security-policy"));
            let html = page.text().await.unwrap();
            assert!(
                html.contains(r#"<meta name="vibegrant-root" content="/vibegrant/">"#),
                "{html}"
            );

            let js = http.get(format!("{base}{prefix}/app/app.js")).send().await.unwrap();
            assert_eq!(js.status(), 200, "{prefix}/app/app.js");

            // The API below the path: the same answer and the same headers as at the root.
            let me = http.get(format!("{base}{prefix}/app/api/me")).send().await.unwrap();
            assert_eq!(me.status(), 401, "{prefix}/app/api/me");
            assert_eq!(me.headers()["cache-control"], "no-store");
            assert_eq!(me.headers()["x-content-type-options"], "nosniff");
            let logout = http.post(format!("{base}{prefix}/app/api/logout"));
            assert_eq!(
                logout.try_clone().unwrap().send().await.unwrap().status(),
                403,
                "no Origin"
            );
            let ok = logout
                .header("Origin", "https://grant.example.org")
                .send()
                .await
                .unwrap();
            assert_eq!(ok.status(), 204);
            let cookie = ok.headers()["set-cookie"].to_str().unwrap().to_owned();
            assert!(cookie.contains("; Path=/vibegrant/app; "), "{cookie}");

            // Without the slash the page is one redirect away, at its public address.
            let bare = http.get(format!("{base}{prefix}/app")).send().await.unwrap();
            assert_eq!(bare.status(), 307, "{prefix}/app");
            assert_eq!(bare.headers()["location"], "/vibegrant/app/");

            let none = http.get(format!("{base}{prefix}/nothing")).send().await.unwrap();
            assert_eq!(none.status(), 404);
            assert_eq!(none.headers()["x-content-type-options"], "nosniff");
        }
        assert_eq!(
            http.get(format!("{base}/other/app/")).send().await.unwrap().status(),
            404
        );
    }

    /// The agent's side under a public path: the link answers with and without the path, and every address
    /// it hands out carries the path.
    #[tokio::test]
    async fn a_link_under_a_public_path_names_the_path() {
        let (s, _mock) =
            setup_with(|settings| settings.public_url = "https://grant.example.org/vibegrant".parse().unwrap()).await;
        let secret = s
            .create_link("alice", vec!["read".into()], 1, Duration::from_secs(900))
            .await
            .unwrap();
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        let router = under_root(api::routes().with_state(s.clone()), &s.settings.root())
            .into_make_service_with_connect_info::<SocketAddr>();
        tokio::spawn(async move { axum::serve(l, router).await.unwrap() });
        for prefix in ["", "/vibegrant"] {
            let text = reqwest::get(format!("http://{addr}{prefix}/l/{secret}"))
                .await
                .unwrap()
                .text()
                .await
                .unwrap();
            assert!(
                text.contains(&format!(
                    "curl -sS https://grant.example.org/vibegrant/l/{secret}/requests "
                )),
                "{text}"
            );
            assert!(text.contains("Ask for the least access and the shortest time that does the job"));
        }
    }

    /// The proxy forwards the path as the client wrote it. Under a public path it sees the same path, still
    /// as written: `%2F` in a resource name stays `%2F`.
    #[tokio::test]
    async fn under_a_public_path_a_route_sees_the_path_as_written() {
        let seen = |uri: axum::http::Uri| async move { uri.to_string() };
        let router = under_root(
            Router::new().route("/k8s/{grant}/{*rest}", axum::routing::any(seen)),
            "/vibegrant/",
        );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(l, router).await.unwrap() });
        let path = "/k8s/abc/api/v1/configmaps/a%2Fb%3Fc?watch=1&l=app%3Dweb";
        for prefix in ["", "/vibegrant"] {
            let got = reqwest::get(format!("http://{addr}{prefix}{path}")).await.unwrap();
            assert_eq!(got.text().await.unwrap(), path, "{prefix}");
        }
    }

    #[tokio::test]
    async fn without_a_public_path_everything_is_at_the_root() {
        let (base, http) = serve("https://grant.example.org").await;
        let page = http.get(format!("{base}/app/")).send().await.unwrap();
        assert!(
            page.text()
                .await
                .unwrap()
                .contains(r#"<meta name="vibegrant-root" content="/">"#)
        );
        let bare = http.get(format!("{base}/app")).send().await.unwrap();
        assert_eq!(
            (bare.status().as_u16(), &bare.headers()["location"]),
            (307, &"/app/".parse().unwrap())
        );
        assert_eq!(
            http.get(format!("{base}/vibegrant/app/"))
                .send()
                .await
                .unwrap()
                .status(),
            404
        );
    }
}
