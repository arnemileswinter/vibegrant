//! What stands in front of the handlers: rate limits for the routes that need no sign-in, the headers every
//! answer carries, and the same-origin rule for the app's state-changing routes.

use std::{
    collections::HashMap,
    convert::Infallible,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::Arc,
    time::Instant,
};

use axum::{
    Json,
    extract::{ConnectInfo, FromRequestParts, Request, State},
    http::{HeaderValue, Method, StatusCode, header, request::Parts},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::json;
use tokio::sync::Semaphore;

/// Sources remembered at once. Beyond it, new sources share one bucket rather than grow the table.
const MAX_SOURCES: usize = 4096;
/// Link calls in flight at once. Each can wait on OpenBao for up to its timeout; without a bound, a burst
/// during an OpenBao stall would pile up connections to it.
const LINK_SLOTS: usize = 64;

const SHARED: IpAddr = IpAddr::V4(Ipv4Addr::UNSPECIFIED);

/// A token bucket per source address: `per_minute` sustained, with ten seconds' worth (at least ten calls)
/// in one burst. In memory only; a restart forgets it.
pub struct Limiter {
    per_minute: u32,
    burst: f64,
    buckets: std::sync::Mutex<HashMap<IpAddr, (f64, Instant)>>,
}

impl Limiter {
    pub fn new(per_minute: u32) -> Self {
        Self {
            per_minute,
            burst: f64::from(per_minute / 6).max(10.0),
            buckets: Default::default(),
        }
    }

    /// One source for the limiter: an IPv4 address, or an IPv6 /64, since one host commands all of its /64.
    fn key(who: IpAddr) -> IpAddr {
        match who {
            IpAddr::V4(_) => who,
            IpAddr::V6(a) => match a.to_ipv4_mapped() {
                Some(v4) => IpAddr::V4(v4),
                None => {
                    let s = a.segments();
                    IpAddr::V6(Ipv6Addr::new(s[0], s[1], s[2], s[3], 0, 0, 0, 0))
                }
            },
        }
    }

    /// Counts one call. `Err` holds the seconds after which the next call will pass.
    pub fn check(&self, who: IpAddr) -> Result<(), u64> {
        if self.per_minute == 0 {
            return Ok(());
        }
        let rate = f64::from(self.per_minute) / 60.0;
        let now = Instant::now();
        let mut key = Self::key(who);
        let mut m = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        if m.len() >= MAX_SOURCES && !m.contains_key(&key) {
            // Forget the sources whose bucket is full again; they lose nothing by it.
            let burst = self.burst;
            m.retain(|_, (tokens, at)| *tokens + now.duration_since(*at).as_secs_f64() * rate < burst);
            if m.len() >= MAX_SOURCES {
                key = SHARED;
            }
        }
        let (tokens, at) = m.entry(key).or_insert((self.burst, now));
        *tokens = (*tokens + now.duration_since(*at).as_secs_f64() * rate).min(self.burst);
        *at = now;
        if *tokens >= 1.0 {
            *tokens -= 1.0;
            Ok(())
        } else {
            Err(((1.0 - *tokens) / rate).ceil().max(1.0) as u64)
        }
    }
}

/// The limits for the routes that anyone can call.
pub struct Limits {
    /// `/l/...`: every well-formed call costs an OpenBao read.
    pub link: Limiter,
    /// The routes that start a sign-in or an enrolment.
    pub signin: Limiter,
    pub link_slots: Semaphore,
}

impl Limits {
    pub fn new(link_per_minute: u32, signin_per_minute: u32) -> Self {
        Self {
            link: Limiter::new(link_per_minute),
            signin: Limiter::new(signin_per_minute),
            link_slots: Semaphore::new(LINK_SLOTS),
        }
    }
}

/// The address a call came from: the peer of the connection. Behind a proxy that is the proxy, and the
/// limits then apply to everything that comes through it; forwarding headers are not believed, since
/// anyone can send them.
pub struct Source(pub IpAddr);

impl<S: Send + Sync> FromRequestParts<S> for Source {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        Ok(Source(
            parts
                .extensions
                .get::<ConnectInfo<SocketAddr>>()
                .map(|c| c.0.ip())
                .unwrap_or(SHARED),
        ))
    }
}

fn set_default(resp: &mut Response, name: header::HeaderName, value: &'static str) {
    if !resp.headers().contains_key(&name) {
        resp.headers_mut().insert(name, HeaderValue::from_static(value));
    }
}

/// Headers for every answer, from one place. `https` says whether the public URL is https (it is, unless
/// someone tests over plain HTTP), and with it whether to pin browsers to TLS.
pub async fn headers(State(https): State<bool>, req: Request, next: Next) -> Response {
    let path = req.uri().path();
    let no_store = path.starts_with("/app/api/") || path.starts_with("/l/");
    let mut resp = next.run(req).await;
    set_default(&mut resp, header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    set_default(&mut resp, header::REFERRER_POLICY, "no-referrer");
    if https {
        set_default(&mut resp, header::STRICT_TRANSPORT_SECURITY, "max-age=31536000");
    }
    if no_store {
        // Link answers hold a secret's worth, API answers a person's view; neither belongs in a cache.
        resp.headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    resp
}

/// Every state-changing call to the app's API must come from the app's own pages. `SameSite=Strict` keeps
/// other sites out but not a page on a sibling subdomain, and the routes without a body are not covered by
/// the JSON content-type rule. Browsers send `Origin` with every such call; where one does not,
/// `Sec-Fetch-Site: same-origin` says the same.
pub async fn same_origin(State(origin): State<Arc<str>>, req: Request, next: Next) -> Response {
    let changes = !matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS);
    if changes && req.uri().path().starts_with("/app/api/") {
        let h = req.headers();
        let ok = match h.get(header::ORIGIN) {
            Some(o) => o.as_bytes() == origin.as_bytes(),
            None => h.get("sec-fetch-site").is_some_and(|v| v.as_bytes() == b"same-origin"),
        };
        if !ok {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({ "error": "this call did not come from the vibegrant app", "code": "bad_origin" })),
            )
                .into_response();
        }
    }
    next.run(req).await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F-08: a source that keeps calling is slowed to the set rate; others are not affected.
    #[test]
    fn a_source_is_limited_and_others_are_not() {
        let l = Limiter::new(30);
        let a: IpAddr = "203.0.113.7".parse().unwrap();
        let b: IpAddr = "203.0.113.8".parse().unwrap();
        for _ in 0..10 {
            assert!(l.check(a).is_ok());
        }
        let wait = l.check(a).unwrap_err();
        assert!((1..=2).contains(&wait), "retry after {wait}s");
        assert!(l.check(b).is_ok());
        // Addresses of one IPv6 /64 are one source; a v4-mapped address is its IPv4 address.
        let v6a: IpAddr = "2001:db8:1:2::1".parse().unwrap();
        let v6b: IpAddr = "2001:db8:1:2:ffff::9".parse().unwrap();
        assert_eq!(Limiter::key(v6a), Limiter::key(v6b));
        assert_eq!(Limiter::key("::ffff:203.0.113.7".parse().unwrap()), a);
    }

    #[test]
    fn zero_turns_a_limit_off() {
        let l = Limiter::new(0);
        for _ in 0..1000 {
            assert!(l.check(SHARED).is_ok());
        }
    }

    #[test]
    fn the_table_of_sources_stays_bounded() {
        let l = Limiter::new(600);
        for i in 0..(MAX_SOURCES as u32 + 500) {
            let _ = l.check(IpAddr::V4(Ipv4Addr::from(0x0b00_0000 + i)));
        }
        assert!(l.buckets.lock().unwrap().len() <= MAX_SOURCES + 1);
    }
}
