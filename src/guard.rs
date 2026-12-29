//! What stands in front of the handlers: rate limits for the routes that need no sign-in, the headers every
//! answer carries, and the same-origin rule for the app's state-changing routes.

use std::{
    collections::HashMap,
    convert::Infallible,
    future::Future,
    io,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    pin::Pin,
    sync::Arc,
    task::{Context as TaskContext, Poll},
    time::{Duration, Instant},
};

use anyhow::{Result, bail};
use axum::{
    Json,
    extract::{ConnectInfo, FromRequestParts, Request, State},
    http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header, request::Parts},
    middleware::Next,
    response::{IntoResponse, Response},
};
use axum_server::accept::Accept;
use serde_json::json;
use sha2::{Digest, Sha256};
use tokio::{
    io::{AsyncRead, AsyncWrite, ReadBuf},
    net::TcpStream,
    sync::{OwnedSemaphorePermit, Semaphore},
};

use crate::metrics;

/// Sources remembered at once. Beyond it, new sources share one bucket rather than grow the table.
const MAX_SOURCES: usize = 4096;
/// Link calls in flight at once. Each can wait on OpenBao for up to its timeout; without a bound, a burst
/// during an OpenBao stall would pile up connections to it.
const LINK_SLOTS: usize = 64;

const SHARED: IpAddr = IpAddr::V4(Ipv4Addr::UNSPECIFIED);

/// A token bucket per source address (and, where it matters, per subject): `per_minute` sustained, with ten
/// seconds' worth (at least ten calls) in one burst. In memory only; a restart forgets it.
pub struct Limiter {
    per_minute: u32,
    burst: f64,
    buckets: std::sync::Mutex<HashMap<(IpAddr, u64), (f64, Instant)>>,
}

/// One source, for everything that counts per source: an IPv4 address, or an IPv6 /64, since one host
/// commands all of its /64.
pub fn source_key(who: IpAddr) -> IpAddr {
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

impl Limiter {
    pub fn new(per_minute: u32) -> Self {
        Self {
            per_minute,
            burst: f64::from(per_minute / 6).max(10.0),
            buckets: Default::default(),
        }
    }

    fn key(who: IpAddr) -> IpAddr {
        source_key(who)
    }

    /// Counts one call from `who`. `Err` holds the seconds after which the next call will pass.
    pub fn check(&self, who: IpAddr) -> Result<(), u64> {
        self.check_for(who, 0)
    }

    /// Counts one call from `who` about `subject`; each subject has a bucket of its own.
    pub fn check_for(&self, who: IpAddr, subject: u64) -> Result<(), u64> {
        if self.per_minute == 0 {
            return Ok(());
        }
        let rate = f64::from(self.per_minute) / 60.0;
        let now = Instant::now();
        let mut key = (Self::key(who), subject);
        let mut m = self.buckets.lock().unwrap_or_else(|e| e.into_inner());
        if m.len() >= MAX_SOURCES && !m.contains_key(&key) {
            // Forget the buckets that are full again; nothing is lost by it.
            let burst = self.burst;
            m.retain(|_, (tokens, at)| *tokens + now.duration_since(*at).as_secs_f64() * rate < burst);
            if m.len() >= MAX_SOURCES {
                key = (SHARED, 0);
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

/// How much more one source may start in total than for one name.
const SIGNIN_CEILING: u32 = 10;

/// The limits for the routes that anyone can call.
pub struct Limits {
    /// `/l/...`: every well-formed call costs an OpenBao read.
    pub link: Limiter,
    /// Starting a sign-in or an enrolment, per source and person name.
    signin: Limiter,
    /// The same, per source whatever the name.
    signin_source: Limiter,
    pub link_slots: Semaphore,
}

impl Limits {
    pub fn new(link_per_minute: u32, signin_per_minute: u32) -> Self {
        Self {
            link: Limiter::new(link_per_minute),
            signin: Limiter::new(signin_per_minute),
            signin_source: Limiter::new(signin_per_minute.saturating_mul(SIGNIN_CEILING)),
            link_slots: Semaphore::new(LINK_SLOTS),
        }
    }

    /// Counts one start of a sign-in or enrolment for `name` from `who`. The limit is per source and name:
    /// where many people share one source address (a proxy in front, an office), someone who hammers one
    /// name uses up that name's allowance and not everybody's. A ceiling per source, ten times as high,
    /// bounds what one source can start across all names.
    pub fn signin(&self, who: IpAddr, name: &str) -> Result<(), u64> {
        self.signin_source.check(who)?;
        let digest = Sha256::digest(name.as_bytes());
        let subject = u64::from_be_bytes(digest[..8].try_into().expect("eight bytes"));
        self.signin.check_for(who, subject)
    }
}

/// A network in CIDR form, or one address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Net {
    addr: IpAddr,
    bits: u8,
}

impl Net {
    pub fn parse(s: &str) -> Option<Self> {
        let (addr, bits) = match s.split_once('/') {
            Some((a, b)) => (a.parse::<IpAddr>().ok()?, Some(b.parse::<u8>().ok()?)),
            None => (s.parse::<IpAddr>().ok()?, None),
        };
        let addr = addr.to_canonical();
        let max = if addr.is_ipv4() { 32 } else { 128 };
        let bits = bits.unwrap_or(max);
        (bits <= max).then_some(Self { addr, bits })
    }

    pub fn contains(&self, ip: IpAddr) -> bool {
        fn prefix(a: u128, b: u128, bits: u8, width: u8) -> bool {
            bits == 0 || (a ^ b) >> (width - bits) == 0
        }
        match (self.addr, ip.to_canonical()) {
            (IpAddr::V4(n), IpAddr::V4(a)) => prefix(u32::from(n).into(), u32::from(a).into(), self.bits, 32),
            (IpAddr::V6(n), IpAddr::V6(a)) => prefix(n.into(), a.into(), self.bits, 128),
            _ => false,
        }
    }
}

/// Where the client's address is taken from. By default from the connection, and nothing a caller sends
/// can change it. With `VG_TRUSTED_PROXIES` and `VG_CLIENT_ADDR_HEADER` set, a connection that comes from
/// one of the named proxies is taken at the word of that header.
pub struct ClientAddr {
    proxies: Vec<Net>,
    header: Option<HeaderName>,
}

impl ClientAddr {
    pub fn new(proxies: &[String], header: Option<&str>) -> Result<Self> {
        let nets = proxies
            .iter()
            .map(|p| {
                Net::parse(p).ok_or_else(|| anyhow::anyhow!("VG_TRUSTED_PROXIES: {p} is not an address or a CIDR"))
            })
            .collect::<Result<Vec<_>>>()?;
        let header = match header {
            Some(h) => {
                Some(HeaderName::from_bytes(h.as_bytes()).map_err(|_| anyhow::anyhow!("VG_CLIENT_ADDR_HEADER"))?)
            }
            None => None,
        };
        // One without the other would silently do nothing, or trust a header from anyone.
        if nets.is_empty() != header.is_none() {
            bail!("VG_TRUSTED_PROXIES and VG_CLIENT_ADDR_HEADER must be set together");
        }
        Ok(Self { proxies: nets, header })
    }

    fn trusted(&self, ip: IpAddr) -> bool {
        self.proxies.iter().any(|n| n.contains(ip))
    }

    /// The client's address for a call that arrived from `peer`. The header is believed only when `peer` is
    /// a trusted proxy. It may list several hops (`X-Forwarded-For: client, proxy1, proxy2`): the client is
    /// the last one that is not itself a trusted proxy, since everything left of it is whatever the client
    /// chose to send. Anything that cannot be read leaves the peer's address in force.
    pub fn of(&self, peer: IpAddr, headers: &HeaderMap) -> IpAddr {
        let peer = peer.to_canonical();
        let Some(name) = &self.header else { return peer };
        if !self.trusted(peer) {
            return peer;
        }
        let mut hops = vec![];
        for value in headers.get_all(name) {
            let Ok(text) = value.to_str() else { return peer };
            hops.extend(text.split(',').map(str::trim));
        }
        for hop in hops.into_iter().rev() {
            let ip = hop
                .parse::<IpAddr>()
                .or_else(|_| hop.parse::<SocketAddr>().map(|a| a.ip()));
            match ip.map(|ip| ip.to_canonical()) {
                Ok(ip) if self.trusted(ip) => continue,
                Ok(ip) => return ip,
                Err(_) => return peer,
            }
        }
        peer
    }
}

/// The client's address as `client_addr` worked it out, for `Source`.
#[derive(Clone, Copy)]
struct Client(IpAddr);

/// Works out the client's address once per call and leaves it for `Source`.
pub async fn client_addr(State(rule): State<Arc<ClientAddr>>, mut req: Request, next: Next) -> Response {
    if let Some(peer) = req.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip()) {
        let client = Client(rule.of(peer, req.headers()));
        req.extensions_mut().insert(client);
    }
    next.run(req).await
}

/// The address a call came from: the peer of the connection, or what a trusted proxy says (`ClientAddr`).
/// Behind a proxy that is not named as trusted, it is the proxy's address, and a limit per source then
/// covers everything that comes through it.
pub struct Source(pub IpAddr);

impl<S: Send + Sync> FromRequestParts<S> for Source {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Infallible> {
        let client = parts.extensions.get::<Client>().map(|c| c.0);
        let peer = || {
            parts
                .extensions
                .get::<ConnectInfo<SocketAddr>>()
                .map(|c| c.0.ip().to_canonical())
        };
        Ok(Source(client.or_else(peer).unwrap_or(SHARED)))
    }
}

/// How long a new connection has to finish its TLS handshake.
const HANDSHAKE: Duration = Duration::from_secs(10);

/// An acceptor that admits a bounded number of connections at once, and of those a bounded number from
/// one source address; one more is closed at once. A slot is held from the moment the connection arrives
/// (so a stalled handshake counts, and ends after ten seconds) until it closes.
#[derive(Clone)]
pub struct Capped<A> {
    inner: A,
    slots: Arc<Semaphore>,
    /// Connections one source may hold at once; 0: as many as the listener takes.
    per_source: usize,
    by_source: Arc<std::sync::Mutex<HashMap<IpAddr, usize>>>,
    /// Whether its connections are part of the connection metrics, which are about the listeners for
    /// agents and approvers.
    counted: bool,
}

impl<A> Capped<A> {
    pub fn new(inner: A, connections: usize, per_source: usize) -> Self {
        Self {
            inner,
            slots: Arc::new(Semaphore::new(connections)),
            per_source,
            by_source: Arc::default(),
            counted: true,
        }
    }

    /// For the operators' listener: its connections are no part of the connection metrics.
    pub fn uncounted(mut self) -> Self {
        self.counted = false;
        self
    }

    /// Counts one more connection from `peer`, unless that source holds its share already.
    fn share(&self, peer: Option<IpAddr>) -> Result<Option<Share>, ()> {
        let Some(source) = peer.filter(|_| self.per_source > 0).map(source_key) else {
            return Ok(None);
        };
        let mut held = self.by_source.lock().unwrap_or_else(|e| e.into_inner());
        let n = held.entry(source).or_insert(0);
        if *n >= self.per_source {
            return Err(());
        }
        *n += 1;
        Ok(Some(Share {
            source,
            by_source: self.by_source.clone(),
        }))
    }
}

/// One connection of a source's share; given back when the connection is dropped.
struct Share {
    source: IpAddr,
    by_source: Arc<std::sync::Mutex<HashMap<IpAddr, usize>>>,
}

impl Drop for Share {
    fn drop(&mut self) {
        let mut held = self.by_source.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(n) = held.get_mut(&self.source) {
            *n -= 1;
            if *n == 0 {
                held.remove(&self.source);
            }
        }
    }
}

/// What a listener accepts: a connection that can say where it comes from.
pub trait Peer {
    fn peer(&self) -> Option<IpAddr>;
}

impl Peer for TcpStream {
    fn peer(&self) -> Option<IpAddr> {
        self.peer_addr().ok().map(|a| a.ip().to_canonical())
    }
}

#[cfg(test)]
impl Peer for tokio::io::DuplexStream {
    fn peer(&self) -> Option<IpAddr> {
        Some(IpAddr::V4(Ipv4Addr::LOCALHOST))
    }
}

impl<A, I, S> Accept<I, S> for Capped<A>
where
    I: Peer,
    A: Accept<I, S>,
    A::Future: Send + 'static,
    A::Stream: Send + 'static,
    A::Service: Send + 'static,
{
    type Stream = Held<A::Stream>;
    type Service = A::Service;
    type Future = Pin<Box<dyn Future<Output = io::Result<(Self::Stream, Self::Service)>> + Send>>;

    fn accept(&self, stream: I, service: S) -> Self::Future {
        // `stream` is dropped on a refusal, which closes the connection.
        let refuse = |why: &'static str| -> Self::Future {
            if self.counted {
                metrics::global().connection_refused();
            }
            Box::pin(std::future::ready(Err(io::Error::other(why))))
        };
        let Ok(permit) = self.slots.clone().try_acquire_owned() else {
            return refuse("too many connections");
        };
        let Ok(share) = self.share(stream.peer()) else {
            return refuse("too many connections from one source");
        };
        let accepting = self.inner.accept(stream, service);
        let counted = self.counted;
        Box::pin(async move {
            let (stream, service) = tokio::time::timeout(HANDSHAKE, accepting)
                .await
                .map_err(|_| io::Error::new(io::ErrorKind::TimedOut, "handshake timed out"))??;
            let held = Held {
                stream,
                _slot: permit,
                _share: share,
                _open: counted.then(|| metrics::global().connection()),
                opening: 0,
            };
            Ok((held, service))
        })
    }
}

/// A connection together with its slot; the slot is free again when the connection is dropped.
pub struct Held<T> {
    stream: T,
    _slot: OwnedSemaphorePermit,
    _share: Option<Share>,
    _open: Option<metrics::Open>,
    /// How many of the first bytes read so far are those of `HTTP2_OPENING`; past its length: some other.
    opening: usize,
}

/// How a client opens HTTP/2 without asking first. vibegrant speaks HTTP/1 only: no client of it needs
/// HTTP/2 (TLS never offers it), and an HTTP/2 connection is not bound by the time limit on request
/// headers, so it could stay open and idle. No HTTP/1 request begins like this.
const HTTP2_OPENING: &[u8] = b"PRI ";

/// How long the body of a call to the link API or the app may take to arrive. Such a body is small.
pub const BODY_READ: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 10 });

/// Reads the whole body of a call before its handler runs, within `BODY_READ` and up to `MAX` bytes: a
/// body that trickles in, or never ends, does not keep a connection. Not for the proxy, whose bodies are
/// streams.
pub async fn whole_body<const MAX: usize>(req: Request, next: Next) -> Response {
    let (parts, body) = req.into_parts();
    match tokio::time::timeout(BODY_READ, axum::body::to_bytes(body, MAX)).await {
        Ok(Ok(bytes)) => next.run(Request::from_parts(parts, bytes.into())).await,
        Ok(Err(_)) => StatusCode::PAYLOAD_TOO_LARGE.into_response(),
        Err(_) => StatusCode::REQUEST_TIMEOUT.into_response(),
    }
}

impl<T: AsyncRead + Unpin> AsyncRead for Held<T> {
    fn poll_read(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        if self.opening > HTTP2_OPENING.len() {
            return Pin::new(&mut self.stream).poll_read(cx, buf);
        }
        let before = buf.filled().len();
        let read = Pin::new(&mut self.stream).poll_read(cx, buf);
        if let Poll::Ready(Ok(())) = read {
            for byte in &buf.filled()[before..] {
                if HTTP2_OPENING.get(self.opening) != Some(byte) {
                    self.opening = HTTP2_OPENING.len() + 1;
                    break;
                }
                self.opening += 1;
                if self.opening == HTTP2_OPENING.len() {
                    return Poll::Ready(Err(io::Error::new(io::ErrorKind::InvalidData, "HTTP/2 is not spoken")));
                }
            }
        }
        read
    }
}

impl<T: AsyncWrite + Unpin> AsyncWrite for Held<T> {
    fn poll_write(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.stream).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut TaskContext<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.stream).poll_shutdown(cx)
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.stream).poll_write_vectored(cx, bufs)
    }

    fn is_write_vectored(&self) -> bool {
        self.stream.is_write_vectored()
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

    /// One caller behind a shared address cannot use up everybody's sign-in starts by hammering one name;
    /// across all names it is stopped at the ceiling.
    #[test]
    fn sign_in_starts_are_limited_per_name_with_a_ceiling_per_source() {
        let limits = Limits::new(600, 30);
        let proxy: IpAddr = "10.0.0.5".parse().unwrap();
        for _ in 0..10 {
            assert!(limits.signin(proxy, "alice").is_ok());
        }
        assert!(
            limits.signin(proxy, "alice").is_err(),
            "the eleventh start for one name passed"
        );
        assert!(
            limits.signin(proxy, "bob").is_ok(),
            "bob was locked out by calls for alice"
        );
        // Another source is not affected by alice's bucket here.
        assert!(limits.signin("10.0.0.6".parse().unwrap(), "alice").is_ok());
        // Many names from one source: the ceiling (300 a minute, 50 at once) ends it.
        let passed = (0..200)
            .filter(|i| limits.signin(proxy, &format!("name-{i}")).is_ok())
            .count();
        assert!((30..=50).contains(&passed), "{passed} starts passed the ceiling");
    }

    #[test]
    fn networks_are_parsed_and_matched() {
        let n = Net::parse("10.1.0.0/16").unwrap();
        assert!(n.contains("10.1.200.3".parse().unwrap()));
        assert!(n.contains("::ffff:10.1.2.3".parse().unwrap()));
        assert!(!n.contains("10.2.0.1".parse().unwrap()));
        assert!(!n.contains("::1".parse().unwrap()));
        let one = Net::parse("192.0.2.7").unwrap();
        assert!(one.contains("192.0.2.7".parse().unwrap()) && !one.contains("192.0.2.8".parse().unwrap()));
        let v6 = Net::parse("fd00:1::/32").unwrap();
        assert!(v6.contains("fd00:1:2::9".parse().unwrap()) && !v6.contains("fd00:2::1".parse().unwrap()));
        assert!(
            Net::parse("0.0.0.0/0")
                .unwrap()
                .contains("203.0.113.1".parse().unwrap())
        );
        for bad in ["", "10.0.0.0/33", "fd00::/129", "proxy.internal", "10.0.0.0/x"] {
            assert!(Net::parse(bad).is_none(), "{bad}");
        }
    }

    fn headers(pairs: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut h = HeaderMap::new();
        for (k, v) in pairs {
            h.append(*k, HeaderValue::from_static(v));
        }
        h
    }

    /// By default no header changes whose call it is.
    #[test]
    fn forwarding_headers_are_not_believed_by_default() {
        let rule = ClientAddr::new(&[], None).unwrap();
        let peer: IpAddr = "203.0.113.9".parse().unwrap();
        let h = headers(&[("x-forwarded-for", "198.51.100.1"), ("x-real-ip", "198.51.100.1")]);
        assert_eq!(rule.of(peer, &h), peer);
    }

    /// With trusted proxies named, the header counts only on connections from them, and only its
    /// right-most hop that is not a proxy: what a client writes into the header itself is to the left of it.
    #[test]
    fn a_trusted_proxy_names_the_client() {
        let rule = ClientAddr::new(&["10.0.0.0/8".into(), "192.0.2.10".into()], Some("X-Forwarded-For")).unwrap();
        let proxy: IpAddr = "10.0.0.5".parse().unwrap();
        let client: IpAddr = "198.51.100.7".parse().unwrap();

        assert_eq!(rule.of(proxy, &headers(&[("x-forwarded-for", "198.51.100.7")])), client);
        // The client claimed to be someone else; the proxy appended the address it saw.
        let spoofed = headers(&[("x-forwarded-for", "203.0.113.200, 198.51.100.7")]);
        assert_eq!(rule.of(proxy, &spoofed), client);
        // Two proxies in a row, and the header split over two lines.
        let chain = headers(&[
            ("x-forwarded-for", "203.0.113.200, 198.51.100.7"),
            ("x-forwarded-for", "192.0.2.10"),
        ]);
        assert_eq!(rule.of(proxy, &chain), client);
        assert_eq!(
            rule.of(proxy, &headers(&[("x-forwarded-for", "198.51.100.7:4711")])),
            client
        );
        // The same header on a connection that does not come from a proxy is ignored.
        let outsider: IpAddr = "203.0.113.9".parse().unwrap();
        assert_eq!(
            rule.of(outsider, &headers(&[("x-forwarded-for", "198.51.100.7")])),
            outsider
        );
        // Nothing usable: the proxy's own address stays in force.
        assert_eq!(rule.of(proxy, &headers(&[])), proxy);
        assert_eq!(rule.of(proxy, &headers(&[("x-forwarded-for", "unknown")])), proxy);
        assert_eq!(
            rule.of(proxy, &headers(&[("x-forwarded-for", "10.0.0.6, 10.0.0.7")])),
            proxy
        );
    }

    #[test]
    fn the_proxy_settings_come_as_a_pair() {
        assert!(ClientAddr::new(&["10.0.0.0/8".into()], None).is_err());
        assert!(ClientAddr::new(&[], Some("X-Forwarded-For")).is_err());
        assert!(ClientAddr::new(&["not-an-address".into()], Some("X-Forwarded-For")).is_err());
        assert!(ClientAddr::new(&["10.0.0.0/8".into()], Some("bad header")).is_err());
    }

    /// One source holds its share of a listener's connections at most, and gets a place back when one of
    /// its connections closes. With 0 a source may hold all of them.
    #[tokio::test]
    async fn one_source_holds_a_share_of_the_connections() {
        use axum_server::accept::DefaultAcceptor;
        let pair = || tokio::io::duplex(8).0;
        let capped = Capped::new(DefaultAcceptor::new(), 8, 2);
        let first = capped.accept(pair(), ()).await.unwrap();
        let _second = capped.accept(pair(), ()).await.unwrap();
        assert!(capped.accept(pair(), ()).await.is_err(), "a third from one source");
        // Another source still gets in.
        assert!(capped.share(Some("203.0.113.9".parse().unwrap())).unwrap().is_some());
        // One IPv6 /64 is one source.
        let a = capped.share(Some("2001:db8::1".parse().unwrap())).unwrap();
        let _b = capped.share(Some("2001:db8::2".parse().unwrap())).unwrap();
        assert!(capped.share(Some("2001:db8::3".parse().unwrap())).is_err());
        drop(a);
        assert!(capped.share(Some("2001:db8::3".parse().unwrap())).is_ok());
        drop(first);
        assert!(capped.accept(pair(), ()).await.is_ok(), "the place was not given back");
        assert!(
            capped.by_source.lock().unwrap().len() <= 2,
            "sources that left are forgotten"
        );

        let open = Capped::new(DefaultAcceptor::new(), 3, 0);
        let _all: Vec<_> = [
            open.accept(pair(), ()).await.unwrap(),
            open.accept(pair(), ()).await.unwrap(),
            open.accept(pair(), ()).await.unwrap(),
        ]
        .into();
        assert!(open.accept(pair(), ()).await.is_err());
    }

    /// F-23: connections beyond the cap are refused, and a slot is free again when its connection closes.
    #[tokio::test]
    async fn connections_are_capped() {
        use axum_server::accept::DefaultAcceptor;
        let capped = Capped::new(DefaultAcceptor::new(), 2, 0);
        let (a, _a) = tokio::io::duplex(8);
        let (b, _b) = tokio::io::duplex(8);
        let (c, _c) = tokio::io::duplex(8);
        let first = capped.accept(a, ()).await.unwrap();
        let _second = capped.accept(b, ()).await.unwrap();
        assert!(capped.accept(c, ()).await.is_err(), "a third connection was admitted");
        drop(first);
        let (d, _d) = tokio::io::duplex(8);
        assert!(capped.accept(d, ()).await.is_ok());
    }
}
