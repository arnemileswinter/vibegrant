//! Pass-through to the Kubernetes API for tokens vibegrant minted. Upgrades (exec, attach, port-forward)
//! are spliced through.

use std::sync::Arc;

use anyhow::{Context, Result};
use axum::{
    Router,
    body::Body,
    extract::{Path, Request, State},
    http::{HeaderValue, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::any,
};
use hyper_rustls::HttpsConnector;
use hyper_util::{
    client::legacy::{Client, connect::HttpConnector},
    rt::{TokioExecutor, TokioIo},
};

use crate::state::{Shared, event};

#[derive(Clone)]
pub struct Proxy {
    s: Shared,
    client: Client<HttpsConnector<HttpConnector>, Body>,
    upstream: Arc<String>,
}

pub fn routes(s: Shared) -> Result<Router> {
    let pem =
        std::fs::read(&s.settings.kube_ca).with_context(|| format!("reading {}", s.settings.kube_ca.display()))?;
    let mut roots = rustls::RootCertStore::empty();
    for c in rustls_pemfile_certs(&pem)? {
        roots.add(c)?;
    }
    #[allow(deprecated)]
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let tls = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth();
    let https = hyper_rustls::HttpsConnectorBuilder::new()
        .with_tls_config(tls)
        .https_only()
        .enable_http1()
        .build();
    let client = Client::builder(TokioExecutor::new()).build(https);
    let p = Proxy {
        upstream: Arc::new(s.settings.kube_api.trim_end_matches('/').to_owned()),
        s,
        client,
    };
    Ok(Router::new().route("/k8s/{grant}/{*rest}", any(forward)).with_state(p))
}

fn rustls_pemfile_certs(pem: &[u8]) -> Result<Vec<rustls::pki_types::CertificateDer<'static>>> {
    use rustls::pki_types::{CertificateDer, pem::PemObject};
    CertificateDer::pem_slice_iter(pem)
        .collect::<Result<Vec<_>, _>>()
        .context("cluster CA PEM")
}

const HOP_BY_HOP: [&str; 6] = [
    "proxy-connection",
    "keep-alive",
    "te",
    "trailer",
    "transfer-encoding",
    "proxy-authorization",
];

async fn forward(State(p): State<Proxy>, Path((grant, rest)): Path<(String, String)>, mut req: Request) -> Response {
    let token = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .unwrap_or("")
        .to_owned();
    let Some(live) = p.s.authorize(&grant, &token).await else {
        // Unknown grant and wrong token look the same: nothing answers without a valid grant.
        return StatusCode::NOT_FOUND.into_response();
    };
    let query = req.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
    let uri: Uri = match format!("{}/{rest}{query}", p.upstream).parse() {
        Ok(u) => u,
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    };
    let upgrading = req.headers().contains_key(header::UPGRADE);
    let client_upgrade = upgrading.then(|| hyper::upgrade::on(&mut req));

    let (mut parts, body) = req.into_parts();
    parts.uri = uri;
    for h in HOP_BY_HOP {
        parts.headers.remove(h);
    }
    if !upgrading {
        parts.headers.remove(header::CONNECTION);
    }
    // Impersonation stays with the token's own RBAC; the agent cannot claim another identity through us.
    let impersonating: Vec<_> = parts
        .headers
        .keys()
        .filter(|k| k.as_str().starts_with("impersonate-"))
        .cloned()
        .collect();
    for k in impersonating {
        parts.headers.remove(k);
    }
    if let Some(host) = parts.uri.authority().map(|a| a.to_string())
        && let Ok(v) = HeaderValue::from_str(&host)
    {
        parts.headers.insert(header::HOST, v);
    }
    let method = parts.method.clone();
    let path = parts.uri.path().to_owned();

    let mut resp = match p.client.request(Request::from_parts(parts, body)).await {
        Ok(r) => r,
        Err(e) => {
            tracing::warn!(error = %e, "upstream");
            return StatusCode::BAD_GATEWAY.into_response();
        }
    };
    event!(
        "proxied",
        request = live.request,
        method = method,
        path = path,
        status = resp.status().as_u16()
    );

    if resp.status() == StatusCode::SWITCHING_PROTOCOLS
        && let Some(client_upgrade) = client_upgrade
    {
        let upstream_upgrade = hyper::upgrade::on(&mut resp);
        tokio::spawn(async move {
            if let (Ok(c), Ok(u)) = (client_upgrade.await, upstream_upgrade.await) {
                let _ = tokio::io::copy_bidirectional(&mut TokioIo::new(c), &mut TokioIo::new(u)).await;
            }
        });
        let (parts, _) = resp.into_parts();
        return Response::from_parts(parts, Body::empty());
    }
    let (parts, body) = resp.into_parts();
    Response::from_parts(parts, Body::new(body))
}
