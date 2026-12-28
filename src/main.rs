mod api;
mod app;
mod bao;
mod config;
mod guard;
#[cfg(test)]
mod hardening_tests;
mod model;
mod proxy;
mod push;
mod seal;
mod state;
mod tls;

use std::{net::SocketAddr, sync::Arc, time::Duration};

use anyhow::{Context, Result};
use axum::{Router, http::StatusCode, middleware};
use tokio_stream::StreamExt;
use tracing::{error, info};

use crate::config::{Settings, Tls};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_current_span(false)
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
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
    let tls = settings.tls;
    let production = settings.acme_production;
    let https = settings.public_url.scheme() == "https";
    let domain = settings.public_url.host_str().context("public URL host")?.to_owned();
    let state = state::State::new(settings).await?;
    let sessions = Arc::new(app::Sessions::default());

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

    // The same headers on every answer of every listener.
    let harden = |r: Router| {
        r.fallback(|| async { StatusCode::NOT_FOUND })
            .layer(middleware::from_fn_with_state(https, guard::headers))
            .into_make_service_with_connect_info::<SocketAddr>()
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

    info!(%listen, ?app_listen, ?tls, "vibegrant listening");
    match tls {
        Tls::Off => {
            if let Some((addr, app)) = private {
                let l = tokio::net::TcpListener::bind(addr).await?;
                tokio::spawn(async move {
                    if let Err(e) = axum::serve(l, app).await {
                        error!(error = %e, "app listener");
                    }
                });
            }
            let l = tokio::net::TcpListener::bind(listen).await?;
            axum::serve(l, public).await?;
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
                let acceptor = acceptor.clone();
                tokio::spawn(async move {
                    if let Err(e) = axum_server::bind(addr).acceptor(acceptor).serve(app).await {
                        error!(error = %e, "app listener");
                    }
                });
            }
            axum_server::bind(listen).acceptor(acceptor).serve(public).await?;
        }
    }
    Ok(())
}
