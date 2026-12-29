//! Pass-through to the Kubernetes API for tokens vibegrant minted. Upgrades (exec, attach, port-forward)
//! are spliced through. A stream lives no longer than its grant: it is cut when the grant is revoked or
//! its time is up.

use std::{
    future::Future,
    net::IpAddr,
    pin::Pin,
    sync::Arc,
    task::{Context as TaskContext, Poll},
};

use anyhow::{Context, Result};
use axum::{
    Router,
    body::{Body, Bytes},
    extract::{Request, State},
    http::{HeaderMap, HeaderValue, StatusCode, Uri, header},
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

use crate::{
    ended,
    state::{Shared, event},
};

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

/// Whether a header says who is calling or from where. The API server, or whatever stands in front of it,
/// may take such a header at its word: impersonation, the identity headers of an authenticating proxy, and
/// the forwarding headers from which the audit log takes its source addresses.
fn claims_identity(name: &str) -> bool {
    ["impersonate-", "x-remote-", "x-forwarded-"]
        .iter()
        .any(|p| name.starts_with(p))
        || matches!(name, "forwarded" | "x-real-ip")
}

/// Leaves the upstream one statement of who calls: the token that was checked, once, and the address the
/// call came from. Nothing the agent wrote about either passes.
fn own_claims_only(headers: &mut HeaderMap, token: &str, source: IpAddr) {
    let claims: Vec<_> = headers
        .keys()
        .filter(|k| claims_identity(k.as_str()))
        .cloned()
        .collect();
    for k in claims {
        headers.remove(k);
    }
    // A second `Authorization` line must not reach a server that might read another one than we did.
    if let Ok(mut v) = HeaderValue::from_str(&format!("Bearer {token}")) {
        v.set_sensitive(true);
        headers.insert(header::AUTHORIZATION, v);
    }
    if let Ok(v) = HeaderValue::from_str(&source.to_string()) {
        headers.insert("x-forwarded-for", v);
    }
}

#[cfg(test)]
mod claims {
    use super::*;

    #[test]
    fn nothing_the_agent_says_about_itself_reaches_the_api_server() {
        let mut h = HeaderMap::new();
        for (k, v) in [
            ("authorization", "Bearer minted"),
            ("authorization", "Bearer another"),
            ("impersonate-user", "system:admin"),
            ("impersonate-group", "system:masters"),
            ("impersonate-extra-scopes", "x"),
            ("x-remote-user", "system:admin"),
            ("x-remote-group", "system:masters"),
            ("x-remote-extra-a", "b"),
            ("x-forwarded-for", "10.0.0.1"),
            ("x-forwarded-for", "10.0.0.2"),
            ("x-forwarded-host", "elsewhere"),
            ("x-real-ip", "10.0.0.1"),
            ("forwarded", "for=10.0.0.1"),
            ("x-stream-protocol-version", "v4.channel.k8s.io"),
            ("accept", "application/json"),
        ] {
            h.append(k, HeaderValue::from_static(v));
        }
        own_claims_only(&mut h, "minted", "203.0.113.7".parse().unwrap());
        let all = |name: &str| h.get_all(name).iter().map(|v| v.to_str().unwrap()).collect::<Vec<_>>();
        assert_eq!(all("authorization"), ["Bearer minted"]);
        assert_eq!(all("x-forwarded-for"), ["203.0.113.7"]);
        let mut left: Vec<&str> = h.keys().map(|k| k.as_str()).collect();
        left.sort_unstable();
        assert_eq!(
            left,
            [
                "accept",
                "authorization",
                "x-forwarded-for",
                "x-stream-protocol-version"
            ]
        );
    }
}

async fn forward(
    State(p): State<Proxy>,
    crate::guard::Source(source): crate::guard::Source,
    mut req: Request,
) -> Response {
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
        // Whoever holds the token of a grant that ended held that grant: telling them tells nobody else.
        if p.s.has_ended(&grant, &token).await {
            event!("refused_ended", request = grant);
            return ended::answer();
        }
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
    // `Connection` can name further headers for the next hop to drop; only `upgrade` is ours to pass on.
    if upgrading {
        parts
            .headers
            .insert(header::CONNECTION, HeaderValue::from_static("Upgrade"));
    } else {
        parts.headers.remove(header::CONNECTION);
    }
    own_claims_only(&mut parts.headers, &token, source);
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
    use crate::{
        model::now,
        state::security_regressions::{ask, setup_with},
    };

    /// What reached the stand-in for the API server: path and query, and the `Authorization` header.
    type Seen = Arc<std::sync::Mutex<Vec<(String, String)>>>;

    /// A stand-in for the API server, with TLS as the proxy demands it. Returns its address, the file with
    /// its certificate and what it saw.
    async fn api_server() -> (String, std::path::PathBuf, Seen) {
        use openssl::{
            asn1::Asn1Time,
            hash::MessageDigest,
            pkey::PKey,
            rsa::Rsa,
            x509::{X509, X509NameBuilder, extension::SubjectAlternativeName},
        };
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let key = PKey::from_rsa(Rsa::generate(2048).unwrap()).unwrap();
        let mut name = X509NameBuilder::new().unwrap();
        name.append_entry_by_text("CN", "localhost").unwrap();
        let name = name.build();
        let mut cert = X509::builder().unwrap();
        cert.set_version(2).unwrap();
        cert.set_subject_name(&name).unwrap();
        cert.set_issuer_name(&name).unwrap();
        cert.set_pubkey(&key).unwrap();
        cert.set_not_before(&Asn1Time::days_from_now(0).unwrap()).unwrap();
        cert.set_not_after(&Asn1Time::days_from_now(1).unwrap()).unwrap();
        let san = SubjectAlternativeName::new()
            .dns("localhost")
            .build(&cert.x509v3_context(None, None))
            .unwrap();
        cert.append_extension(san).unwrap();
        cert.sign(&key, MessageDigest::sha256()).unwrap();
        let cert = cert.build();
        let ca = std::env::temp_dir().join(format!(
            "vibegrant-proxy-{}-{}.pem",
            std::process::id(),
            crate::model::random_token(6)
        ));
        std::fs::write(&ca, cert.to_pem().unwrap()).unwrap();

        let seen = Seen::default();
        let record = seen.clone();
        let app = Router::new().fallback(move |req: Request| {
            let record = record.clone();
            async move {
                let auth = req.headers().get(header::AUTHORIZATION);
                let auth = auth.and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
                record.lock().unwrap().push((req.uri().to_string(), auth));
                axum::Json(serde_json::json!({ "kind": "CronJob" }))
            }
        });
        let tls = axum_server::tls_rustls::RustlsConfig::from_der(
            vec![cert.to_der().unwrap()],
            key.private_key_to_pkcs8().unwrap(),
        )
        .await
        .unwrap();
        let handle = axum_server::Handle::new();
        let server = axum_server::bind_rustls("127.0.0.1:0".parse().unwrap(), tls).handle(handle.clone());
        tokio::spawn(async move { server.serve(app.into_make_service()).await.unwrap() });
        let port = handle.listening().await.unwrap().port();
        (format!("https://localhost:{port}"), ca, seen)
    }

    /// The proxy as `main` serves it, in front of `api_server`, with one live grant of the token `tok-1`.
    /// Returns the proxy's address, the grant's ID, the state and what the API server saw.
    async fn proxy_with_a_grant(public_url: &str) -> (String, String, Shared, Seen) {
        let (kube_api, ca, seen) = api_server().await;
        let (s, _mock) = setup_with(|settings| {
            settings.public_url = public_url.parse().unwrap();
            settings.kube_api = kube_api;
            settings.kube_ca = ca.clone();
        })
        .await;
        let router = routes(s.clone()).unwrap().fallback(|| async { StatusCode::NOT_FOUND });
        let _ = std::fs::remove_file(ca);
        let router = crate::under_root(router, &s.settings.root());
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = l.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(l, router).await.unwrap() });

        let secret = s
            .create_link("alice", vec!["read".into()], 1, Duration::from_secs(900))
            .await
            .unwrap();
        let r = s
            .create_request(&secret, ask("read", "", Duration::from_secs(3600)))
            .await
            .unwrap();
        s.approve(&r.id, "alice", r.grant.clone()).await.unwrap();
        (format!("http://{addr}"), r.id, s, seen)
    }

    async fn get(url: String, token: &str) -> reqwest::Response {
        let mut req = reqwest::Client::new().get(url);
        if !token.is_empty() {
            req = req.bearer_auth(token);
        }
        req.send().await.unwrap()
    }

    /// The holder of an ended grant's token is told that the grant has ended, in the form kubectl prints.
    /// Everybody else gets the answer of a path that does not exist, as before.
    #[tokio::test]
    async fn the_token_of_an_ended_grant_is_told_so_and_nobody_else() {
        let (base, id, s, seen) = proxy_with_a_grant("https://grant.example.org").await;
        let call = |grant: &str, token: &'static str| get(format!("{base}/k8s/{grant}/api/v1/pods"), token);
        let told = |r: reqwest::Response| async move {
            assert_eq!(r.status(), 401);
            assert_eq!(r.headers()["content-type"], "application/json");
            let status: serde_json::Value = r.json().await.unwrap();
            assert_eq!(
                (&status["kind"], &status["reason"], &status["code"]),
                (&"Status".into(), &"Unauthorized".into(), &401.into())
            );
            assert_eq!(status["message"], ended::MESSAGE);
        };

        assert_eq!(call(&id, "tok-1").await.status(), 200);
        assert_eq!(call(&id, "tok-2").await.status(), 404, "a live grant, another token");

        s.revoke(&id, "alice").await.unwrap();
        told(call(&id, "tok-1").await).await;
        // Without the token itself an ended grant is like one that never was.
        for (grant, token) in [(id.as_str(), "tok-2"), (id.as_str(), ""), ("AAAAAAAAAAAAAAAA", "tok-1")] {
            let r = call(grant, token).await;
            assert_eq!(r.status(), 404, "{grant} {token}");
            assert_eq!(r.text().await.unwrap(), "");
        }
        assert_eq!(
            seen.lock().unwrap().len(),
            1,
            "only the live grant's call was forwarded"
        );

        // A restart knows it from the grant's record.
        s.ended.forget_before(u64::MAX);
        assert_eq!(call(&id, "tok-1").await.status(), 404);
        s.reload_live().await.unwrap();
        told(call(&id, "tok-1").await).await;

        // A day after its end it is forgotten.
        s.ended.forget_before(now() + ended::REMEMBERED_SECS + 1);
        assert_eq!(call(&id, "tok-1").await.status(), 404);
    }

    #[tokio::test]
    async fn a_grant_whose_time_is_up_is_told_so_before_and_after_the_sweep() {
        let (base, id, s, _seen) = proxy_with_a_grant("https://grant.example.org").await;
        let call = |token: &'static str| get(format!("{base}/k8s/{id}/api/v1/pods"), token);
        s.live.lock().await.get_mut(&id).unwrap().expires = now() - 1;
        assert_eq!(call("tok-1").await.status(), 401);
        assert_eq!(call("tok-2").await.status(), 404);
        s.sweep().await.unwrap();
        assert!(!s.live.lock().await.contains_key(&id));
        assert_eq!(call("tok-1").await.status(), 401);
        assert_eq!(call("tok-2").await.status(), 404);
    }

    /// kubectl builds the address of a typed call and of discovery below the kubeconfig's `server`, which
    /// is `<public URL>/k8s/<grant>`. For `kubectl get --raw <path>` it replaces the whole path of `server`
    /// with `<path>`, so the grant is no longer named and the call is one without a grant. The path that
    /// works is the one with the path of `server` written in front.
    #[tokio::test]
    async fn kubectl_raw_paths_need_the_path_of_the_server_in_front() {
        for (public_url, root) in [
            ("https://grant.example.org", ""),
            ("https://grant.example.org/vibegrant", "/vibegrant"),
        ] {
            let (base, id, _s, seen) = proxy_with_a_grant(public_url).await;
            let cronjob = "/apis/batch/v1/namespaces/shop/cronjobs/nightly";
            let forwarded = |path: String| {
                let seen = seen.clone();
                let url = format!("{base}{path}");
                async move {
                    let before = seen.lock().unwrap().len();
                    let status = get(url, "tok-1").await.status().as_u16();
                    let new = seen.lock().unwrap()[before..].to_vec();
                    (status, new)
                }
            };
            let reached = |path: &str| (200, vec![(path.to_owned(), "Bearer tok-1".to_owned())]);

            // `kubectl get cronjob -n shop nightly`: discovery, then the object.
            for path in ["/api?timeout=32s", "/apis?timeout=32s", cronjob] {
                assert_eq!(forwarded(format!("{root}/k8s/{id}{path}")).await, reached(path));
            }
            // `kubectl get --raw /apis/batch/...`: the grant is not in what kubectl sends.
            assert_eq!(forwarded(cronjob.to_owned()).await, (404, vec![]));
            // `kubectl get --raw <path of server>/apis/batch/...`.
            assert_eq!(forwarded(format!("{root}/k8s/{id}{cronjob}")).await, reached(cronjob));
        }
    }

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
