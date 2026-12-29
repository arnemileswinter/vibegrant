//! Pass-through to the Kubernetes API for tokens vibegrant minted. Upgrades (exec, attach, port-forward)
//! are spliced through. A stream lives no longer than its grant: it is cut when the grant is revoked or
//! its time is up.

use std::{
    future::Future,
    pin::Pin,
    sync::Arc,
    task::{Context as TaskContext, Poll},
};

use anyhow::{Context, Result};
use axum::{
    Router,
    body::{Body, Bytes},
    extract::{Request, State},
    http::{HeaderValue, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    routing::any,
};
use hyper::body::{Body as HttpBody, Frame};
use hyper_rustls::HttpsConnector;
use hyper_util::{
    client::legacy::{Client, connect::HttpConnector},
    rt::{TokioExecutor, TokioIo},
};
use tokio::io::{AsyncRead, AsyncWrite};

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

type Ended = Pin<Box<dyn Future<Output = ()> + Send>>;

/// A response body that ends, with an error, when its grant ends. `kubectl logs -f` and watches are
/// ordinary responses that never finish on their own.
struct UntilEnded<B> {
    body: B,
    ended: Option<Ended>,
}

impl<B> HttpBody for UntilEnded<B>
where
    B: HttpBody<Data = Bytes> + Unpin,
    B::Error: Into<axum::BoxError>,
{
    type Data = Bytes;
    type Error = axum::BoxError;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Self::Error>>> {
        match self.ended.as_mut().map(|e| e.as_mut().poll(cx)) {
            // An error, not a clean end: the client must not take a cut stream for a complete answer.
            Some(Poll::Ready(())) => {
                self.ended = None;
                return Poll::Ready(Some(Err("the grant ended".into())));
            }
            None => return Poll::Ready(None),
            Some(Poll::Pending) => {}
        }
        Pin::new(&mut self.body).poll_frame(cx).map_err(Into::into)
    }

    // As the upstream body says, so that an answer of known length is still sent with its length.
    fn is_end_stream(&self) -> bool {
        self.ended.is_none() || self.body.is_end_stream()
    }

    fn size_hint(&self) -> hyper::body::SizeHint {
        self.body.size_hint()
    }
}

/// Copies both ways until either side closes or the grant ends; then both connections are dropped.
async fn splice<C, U>(mut client: C, mut upstream: U, ended: impl Future<Output = ()>) -> bool
where
    C: AsyncRead + AsyncWrite + Unpin,
    U: AsyncRead + AsyncWrite + Unpin,
{
    tokio::select! {
        _ = tokio::io::copy_bidirectional(&mut client, &mut upstream) => false,
        _ = ended => true,
    }
}

/// The grant a call names and the URI to forward it to, from the path and query as the client wrote them.
/// A decoded path, parsed again, would turn `%2F`, `%3F` and `%23` in a resource name into a separator, a
/// query and a fragment.
fn target(upstream: &str, uri: &Uri) -> Option<(String, Result<Uri, axum::http::uri::InvalidUri>)> {
    let (grant, rest) = uri.path().strip_prefix("/k8s/")?.split_once('/')?;
    let query = uri.query().map(|q| format!("?{q}")).unwrap_or_default();
    Some((grant.to_owned(), format!("{upstream}/{rest}{query}").parse()))
}

async fn forward(State(p): State<Proxy>, mut req: Request) -> Response {
    let Some((grant, uri)) = target(&p.upstream, req.uri()) else {
        return StatusCode::NOT_FOUND.into_response();
    };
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
    let Ok(uri) = uri else {
        return StatusCode::BAD_REQUEST.into_response();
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
            event!(
                "proxied",
                request = live.request,
                method = method,
                path = path,
                status = 502
            );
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
        let ended = live.ended();
        tokio::spawn(async move {
            if let (Ok(c), Ok(u)) = (client_upgrade.await, upstream_upgrade.await)
                && splice(TokioIo::new(c), TokioIo::new(u), ended).await
            {
                event!("stream_cut", request = live.request, path = path);
            }
        });
        let (parts, _) = resp.into_parts();
        return Response::from_parts(parts, Body::empty());
    }
    let (parts, body) = resp.into_parts();
    Response::from_parts(
        parts,
        Body::new(UntilEnded {
            body,
            ended: Some(Box::pin(live.ended())),
        }),
    )
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use http_body_util::BodyExt;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::*;

    /// F-21: the path and query reach the API server as the client wrote them.
    #[test]
    fn the_path_is_forwarded_as_sent() {
        let up = "https://kubernetes.default.svc";
        let fwd = |path: &str| {
            let (grant, uri) = target(up, &path.parse().unwrap()).unwrap();
            (grant, uri.unwrap().to_string())
        };
        assert_eq!(
            fwd("/k8s/abc/api/v1/namespaces/shop/pods?watch=1&labelSelector=app%3Dweb"),
            (
                "abc".into(),
                format!("{up}/api/v1/namespaces/shop/pods?watch=1&labelSelector=app%3Dweb")
            )
        );
        // Encoded separators stay encoded: they are part of a name, not of the path's structure.
        assert_eq!(
            fwd("/k8s/abc/api/v1/namespaces/shop/configmaps/a%2Fb%3Fc%23d").1,
            format!("{up}/api/v1/namespaces/shop/configmaps/a%2Fb%3Fc%23d")
        );
        assert_eq!(
            fwd("/k8s/abc/apis/x/..%2F..%2Fsecrets").1,
            format!("{up}/apis/x/..%2F..%2Fsecrets")
        );
        // An encoded grant ID is not decoded into one that exists.
        assert_eq!(fwd("/k8s/ab%63/api").0, "ab%63");
        assert!(target(up, &"/k8s/abc".parse().unwrap()).is_none());
        assert!(target(up, &"/other/abc/api".parse().unwrap()).is_none());
    }

    /// F-05: an upgraded stream (exec, port-forward) carries data while the grant lives and is closed on
    /// both sides the moment the grant ends.
    #[tokio::test]
    async fn a_spliced_stream_ends_with_its_grant() {
        let (mut agent, proxy_side_a) = tokio::io::duplex(64);
        let (proxy_side_b, mut cluster) = tokio::io::duplex(64);
        let (end, ended) = tokio::sync::oneshot::channel::<()>();
        let task = tokio::spawn(splice(proxy_side_a, proxy_side_b, async move {
            let _ = ended.await;
        }));

        agent.write_all(b"ls\n").await.unwrap();
        let mut buf = [0u8; 3];
        cluster.read_exact(&mut buf).await.unwrap();
        assert_eq!(&buf, b"ls\n");
        cluster.write_all(b"ok\n").await.unwrap();
        agent.read_exact(&mut buf).await.unwrap();
        assert_eq!(&buf, b"ok\n");

        end.send(()).unwrap();
        assert!(task.await.unwrap(), "the splice must report that it was cut");
        // Both ends see the connection closed; nothing more passes.
        assert_eq!(agent.read(&mut buf).await.unwrap(), 0);
        assert_eq!(cluster.read(&mut buf).await.unwrap(), 0);
    }

    /// F-05: a streaming response body (logs -f, watch) is cut with an error when the grant ends.
    #[tokio::test]
    async fn a_streaming_body_ends_with_its_grant() {
        let (tx, rx) = tokio::sync::mpsc::channel::<Result<Bytes, std::io::Error>>(4);
        let upstream = Body::from_stream(tokio_stream::wrappers::ReceiverStream::new(rx));
        let (end, ended) = tokio::sync::oneshot::channel::<()>();
        let mut body = UntilEnded {
            body: upstream,
            ended: Some(Box::pin(async move {
                let _ = ended.await;
            })),
        };
        tx.send(Ok(Bytes::from_static(b"line 1\n"))).await.unwrap();
        let first = body.frame().await.unwrap().unwrap();
        assert_eq!(first.into_data().unwrap(), "line 1\n");
        // Nothing is waiting and the upstream stays open: the body is pending, as a followed log is.
        assert!(
            tokio::time::timeout(Duration::from_millis(50), body.frame())
                .await
                .is_err()
        );
        end.send(()).unwrap();
        assert!(
            body.frame().await.unwrap().is_err(),
            "the cut must be an error, not a clean end"
        );
        assert!(body.frame().await.is_none());
        drop(tx);
    }
}
