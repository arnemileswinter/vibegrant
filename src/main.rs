mod api;
mod app;
mod bao;
mod config;
mod model;
mod proxy;
mod push;
mod seal;
mod state;
mod tls;

use std::{sync::Arc, time::Duration};

use anyhow::{Context, Result};
use axum::{Router, http::StatusCode};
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
    let listen: std::net::SocketAddr = settings.listen.parse().context("VG_LISTEN")?;
    let tls = settings.tls;
    let production = settings.acme_production;
    let domain = settings.public_url.host_str().context("public URL host")?.to_owned();
    let state = state::State::new(settings).await?;

    let sweeper = state.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(60));
        loop {
            tick.tick().await;
            if let Err(e) = sweeper.sweep().await {
                error!(error = %e, "sweep");
            }
        }
    });

    let app = Router::new()
        .merge(api::routes().with_state(state.clone()))
        .merge(app::routes(state.clone()))
        .merge(proxy::routes(state.clone())?)
        .fallback(|| async { StatusCode::NOT_FOUND });

    info!(%listen, ?tls, "vibegrant listening");
    match tls {
        Tls::Off => {
            let l = tokio::net::TcpListener::bind(listen).await?;
            axum::serve(l, app).await?;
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
            axum_server::bind(listen)
                .acceptor(acceptor)
                .serve(app.into_make_service())
                .await?;
        }
    }
    Ok(())
}
