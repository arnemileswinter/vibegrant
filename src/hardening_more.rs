//! Further tests through the HTTP routes, with the helpers of `hardening_tests.rs`.

use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::*;

/// A cookie of the session's name that the server never gave out (set by another host of the domain, for a
/// wider domain or a longer path) arrives before the real one. The session still holds.
#[tokio::test]
async fn a_planted_cookie_does_not_stand_in_front_of_the_session() {
    let (s, _mock) = setup().await;
    let base = serve_app(&s).await;
    let session = enrol(&s, &base, "alice", &Authenticator::new()).await;
    let name = session.split('=').next().unwrap();

    let planted = format!("{name}=planted; other=1; {session}");
    let me = call(&base, "GET", "/app/api/me", &planted, None).await;
    assert_eq!(me.status(), 200, "the planted cookie hid the session");
    assert_eq!(me.json::<Value>().await.unwrap()["person"], "alice");

    // A cookie whose name only begins like the session's is not it.
    let other = format!("{name}x={}", session.split('=').nth(1).unwrap());
    assert_eq!(call(&base, "GET", "/app/api/me", &other, None).await.status(), 401);
    let none = format!("{name}=planted");
    assert_eq!(call(&base, "GET", "/app/api/me", &none, None).await.status(), 401);
}

/// A request through a valid link whose body never arrives is ended; it does not keep its place among the
/// link calls in flight.
#[tokio::test]
async fn a_request_body_that_never_arrives_is_given_up() {
    let (s, _mock) = setup().await;
    let base = serve_agent_api(&s).await;
    let secret = s
        .create_link("alice", vec!["read".into()], 1, Duration::from_secs(900))
        .await
        .unwrap();
    let before = s.limits.link_slots.available_permits();

    let mut stalled = tokio::net::TcpStream::connect(base.trim_start_matches("http://"))
        .await
        .unwrap();
    let head = format!(
        "POST /l/{secret}/requests HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: 4096\r\n\r\n{{"
    );
    stalled.write_all(head.as_bytes()).await.unwrap();
    let answer = tokio::time::timeout(Duration::from_secs(5), async {
        let mut buf = [0u8; 64];
        let n = stalled.read(&mut buf).await.unwrap();
        String::from_utf8_lossy(&buf[..n]).into_owned()
    })
    .await
    .expect("the stalled request was never answered");
    assert!(answer.starts_with("HTTP/1.1 408"), "{answer}");
    assert_eq!(s.limits.link_slots.available_permits(), before);
    // The link was not used up by it.
    assert_eq!(s.link_by_secret(&secret).await.unwrap().unwrap().used, 0);
}

/// A second process on the same storage, as after a restart. The catalogue file of `setup` is gone by now.
async fn restarted(s: &Shared) -> Shared {
    std::fs::write(
        &s.settings.entitlements,
        "[persons.alice]\n[entitlements.read]\ndescription = \"r\"\npermissions = \"r\"\n\
         role = \"vibegrant-read\"\ncluster_wide = true\nmax_ttl = \"8h\"\napprovers = [\"alice\"]\n",
    )
    .unwrap();
    let again = crate::state::State::new(s.settings.clone()).await.unwrap();
    let _ = std::fs::remove_file(&s.settings.entitlements);
    again
}

/// An approved grant whose time is up, as the next sweep finds it.
async fn ended_grant(s: &Shared) -> String {
    let r = pending_request(s, "read", "").await;
    s.approve(&r.id, "alice", r.grant.clone()).await.unwrap();
    let key = format!("requests/{}", r.id);
    let mut rec = s.request(&r.id).await.unwrap().unwrap();
    rec.expires = Some(now() - 1);
    s.bao.put(&key, &rec).await.unwrap();
    key
}

/// A grant ends while OpenBao cannot delete what it created, and vibegrant restarts before it can. The
/// record names the lease as left: the new process asks again, says so in its gauges from the start, and
/// keeps the record however old it is until the lease is gone.
#[tokio::test]
async fn a_lease_not_ended_before_a_restart_is_ended_after_it() {
    let (s, mock) = setup().await;
    let key = ended_grant(&s).await;
    mock.lock().unwrap().fail_revoke = true;
    s.sweep().await.unwrap();
    assert_eq!(stored(&mock, &key)["status"], "expired");
    assert!(stored(&mock, &key).get("lease_ended").is_none());
    assert!(mock.lock().unwrap().revoked.is_empty());
    assert_eq!(s.waiting().await, (0, 1));

    let s2 = restarted(&s).await;
    assert_eq!(s2.waiting().await, (0, 1), "the restart forgot the lease");
    // Still refused, and the record is older than the week after which records are forgotten.
    let mut rec = s2.request(key.trim_start_matches("requests/")).await.unwrap().unwrap();
    rec.created = now() - 30 * 86400;
    s2.bao.put(&key, &rec).await.unwrap();
    s2.sweep().await.unwrap();
    assert_eq!(
        stored(&mock, &key)["status"],
        "expired",
        "a record with a lease left was forgotten"
    );
    assert_eq!(s2.waiting().await, (0, 1));

    mock.lock().unwrap().fail_revoke = false;
    s2.sweep().await.unwrap();
    assert_eq!(mock.lock().unwrap().revoked, ["kubernetes/creds/vibegrant-read/1"]);
    assert!(stored(&mock, &key)["lease_ended"].as_u64().is_some());
    assert_eq!(s2.waiting().await, (0, 0));
    // Done: it is not asked about again, and now the old record goes.
    s2.sweep().await.unwrap();
    assert_eq!(mock.lock().unwrap().revoked.len(), 1);
    assert!(!mock.lock().unwrap().kv.contains_key(&key));
}

/// A grant that ends in the ordinary way has its lease ended and recorded in the same sweep.
#[tokio::test]
async fn an_ended_grant_records_that_its_lease_is_gone() {
    let (s, mock) = setup().await;
    let key = ended_grant(&s).await;
    s.sweep().await.unwrap();
    assert_eq!(stored(&mock, &key)["status"], "expired");
    assert!(stored(&mock, &key)["lease_ended"].as_u64().is_some());
    assert_eq!(s.waiting().await, (0, 0));
    s.sweep().await.unwrap();
    assert_eq!(mock.lock().unwrap().revoked.len(), 1);

    // A revoked grant too.
    let r = pending_request(&s, "read", "").await;
    s.approve(&r.id, "alice", r.grant.clone()).await.unwrap();
    s.revoke(&r.id, "alice").await.unwrap();
    assert!(
        stored(&mock, &format!("requests/{}", r.id))["lease_ended"]
            .as_u64()
            .is_some()
    );
}

/// A lease that was minted and could be neither recorded nor revoked is written to storage, so that a
/// restart still knows it; a revocation that is recorded and not complete counts after a restart as well.
#[tokio::test]
async fn an_unrecorded_lease_and_an_open_revocation_survive_a_restart() {
    let (s, mock) = setup().await;
    let open = pending_request(&s, "read", "").await;
    s.approve(&open.id, "alice", open.grant.clone()).await.unwrap();

    let r = pending_request(&s, "read", "").await;
    {
        let mut g = mock.lock().unwrap();
        g.fail_put_of = Some(format!("requests/{}", r.id));
        g.fail_revoke = true;
    }
    s.approve(&r.id, "alice", r.grant.clone()).await.unwrap_err();
    assert_eq!(
        stored(&mock, "state/leases"),
        json!(["kubernetes/creds/vibegrant-read/2"])
    );
    let _ = s.revoke(&open.id, "alice").await;
    assert_eq!(stored(&mock, &format!("requests/{}", open.id))["status"], "revoking");
    assert_eq!(s.waiting().await, (1, 1));

    let s2 = restarted(&s).await;
    assert_eq!(s2.waiting().await, (1, 1), "the restart forgot what is left to do");
    assert!(s2.live.lock().await.is_empty());
    s2.sweep().await.unwrap();
    assert_eq!(s2.waiting().await, (1, 1));

    mock.lock().unwrap().fail_revoke = false;
    s2.sweep().await.unwrap();
    let mut revoked = mock.lock().unwrap().revoked.clone();
    revoked.sort();
    assert_eq!(
        revoked,
        ["kubernetes/creds/vibegrant-read/1", "kubernetes/creds/vibegrant-read/2"]
    );
    assert_eq!(stored(&mock, "state/leases"), json!([]));
    assert_eq!(s2.waiting().await, (0, 0));
}

/// The list of unrecorded leases could not be written when the lease was left over (storage was down too).
/// The sweep writes it once it can.
#[tokio::test]
async fn the_list_of_unrecorded_leases_is_written_once_storage_takes_it() {
    let (s, mock) = setup().await;
    let r = pending_request(&s, "read", "").await;
    {
        let mut g = mock.lock().unwrap();
        g.fail_put_of = Some(format!("requests/{}", r.id));
        g.fail_revoke = true;
    }
    // The record cannot be written, and after it nothing else either.
    let down = mock.clone();
    let failing = s.approve(&r.id, "alice", r.grant.clone());
    let (out, ()) = tokio::join!(failing, async move {
        while down.lock().unwrap().mints.is_empty() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    });
    out.unwrap_err();
    assert_eq!(s.waiting().await.1, 1);
    {
        let mut g = mock.lock().unwrap();
        g.kv.remove("state/leases");
        g.fail_put_of = None;
    }
    // KV lost the entry (as if its write had failed); the lease is still refused. The sweep stores it.
    s.sweep().await.unwrap();
    assert_eq!(s.waiting().await.1, 1);
    mock.lock().unwrap().fail_revoke = false;
    s.sweep().await.unwrap();
    assert_eq!(mock.lock().unwrap().revoked, ["kubernetes/creds/vibegrant-read/1"]);
    assert_eq!(stored(&mock, "state/leases"), json!([]));
}

/// The engine is made to read its credential again once a minute at most, however many calls meet the
/// refusal: a reset that did not help is not repeated by every approval and every lease of every sweep.
#[tokio::test]
async fn the_engine_is_reset_once_a_minute_at_most() {
    const REFUSED: &str = r#"{"errors":["1 error occurred:\n\t* Unauthorized\n\n"]}"#;
    let (s, mock) = setup_with(|st| st.bao_engine_reset = true).await;
    let first = pending_request(&s, "read", "").await;
    let second = pending_request(&s, "read", "").await;
    mock.lock().unwrap().fail_mint = Some((500, REFUSED.into()));
    s.approve(&first.id, "alice", first.grant.clone()).await.unwrap();
    assert_eq!(mock.lock().unwrap().resets, 1);

    // Refused again at once: no second write, the failure is reported as it is.
    mock.lock().unwrap().fail_mint = Some((500, REFUSED.into()));
    for _ in 0..3 {
        s.approve(&second.id, "alice", second.grant.clone()).await.unwrap_err();
    }
    assert_eq!(mock.lock().unwrap().resets, 1);
    assert!(s.engine_refused().is_some());

    s.a_minute_passes_for_the_engine();
    s.approve(&second.id, "alice", second.grant.clone()).await.unwrap();
    assert_eq!(mock.lock().unwrap().resets, 2);
}

/// A call to the app whose body never arrives is ended.
#[tokio::test]
async fn an_app_body_that_never_arrives_is_given_up() {
    let (s, _mock) = setup().await;
    let base = serve_app(&s).await;
    let mut stalled = tokio::net::TcpStream::connect(base.trim_start_matches("http://"))
        .await
        .unwrap();
    let head = format!(
        "POST /app/api/login/start HTTP/1.1\r\nHost: x\r\nOrigin: {ORIGIN}\r\nContent-Type: application/json\r\nContent-Length: 4096\r\n\r\n{{"
    );
    stalled.write_all(head.as_bytes()).await.unwrap();
    let answer = tokio::time::timeout(Duration::from_secs(5), async {
        let mut buf = [0u8; 64];
        let n = stalled.read(&mut buf).await.unwrap();
        String::from_utf8_lossy(&buf[..n]).into_owned()
    })
    .await
    .expect("the stalled call was never answered");
    assert!(answer.starts_with("HTTP/1.1 408"), "{answer}");
}

/// The listeners speak HTTP/1 only: a connection that opens with HTTP/2 gets no HTTP/2 answer and is not
/// kept.
#[tokio::test]
async fn http2_is_not_spoken() {
    let handle = axum_server::Handle::new();
    let mut server = axum_server::bind("127.0.0.1:0".parse().unwrap())
        .acceptor(guard::Capped::new(axum_server::accept::DefaultAcceptor::new(), 8, 8))
        .handle(handle.clone());
    crate::http1_timed(server.http_builder());
    let router = axum::Router::new().route("/", axum::routing::get(|| async { "ok" }));
    tokio::spawn(server.serve(router.into_make_service()));
    let addr = handle.listening().await.unwrap();

    let mut h2 = tokio::net::TcpStream::connect(addr).await.unwrap();
    // The preface and an empty SETTINGS frame, as a client with prior knowledge sends them.
    h2.write_all(b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n\x00\x00\x00\x04\x00\x00\x00\x00\x00")
        .await
        .unwrap();
    let got = tokio::time::timeout(Duration::from_secs(5), async {
        let mut all = vec![];
        h2.read_to_end(&mut all).await.map(|_| all)
    })
    .await
    .expect("the connection stayed open");
    let got = got.unwrap_or_default();
    assert!(
        got.is_empty() || got.starts_with(b"HTTP/1.1 "),
        "an HTTP/2 answer: {got:?}"
    );

    let mut h1 = tokio::net::TcpStream::connect(addr).await.unwrap();
    h1.write_all(b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
        .await
        .unwrap();
    let mut answer = String::new();
    h1.read_to_string(&mut answer).await.unwrap();
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
}
