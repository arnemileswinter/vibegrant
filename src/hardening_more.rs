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
