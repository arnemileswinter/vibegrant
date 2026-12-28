//! Web Push: message encryption (RFC 8291, aes128gcm) and VAPID (RFC 8292).

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use aes_gcm::{Aes128Gcm, KeyInit, Nonce, aead::Aead};
use anyhow::{Context, Result, bail};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use hkdf::Hkdf;
use p256::{
    PublicKey, SecretKey,
    ecdsa::{Signature, SigningKey, signature::Signer},
    elliptic_curve::sec1::ToEncodedPoint,
};
use rand::RngCore;
use sha2::Sha256;

use crate::model::PushSubscription;

/// The application server's VAPID key pair.
pub struct Vapid {
    key: SigningKey,
}

impl Vapid {
    pub fn generate() -> Self {
        Self {
            key: SigningKey::random(&mut rand::rngs::OsRng),
        }
    }

    pub fn from_b64(secret: &str) -> Result<Self> {
        let bytes = B64
            .decode(secret)
            .map_err(|_| anyhow::anyhow!("the stored VAPID key is not base64url"))?;
        Ok(Self {
            key: SigningKey::from_slice(&bytes)
                .map_err(|_| anyhow::anyhow!("the stored VAPID key is not a P-256 key"))?,
        })
    }

    pub fn secret_b64(&self) -> String {
        B64.encode(self.key.to_bytes())
    }

    /// Uncompressed public point, base64url: the browser's `applicationServerKey`.
    pub fn public_b64(&self) -> String {
        B64.encode(self.key.verifying_key().to_encoded_point(false).as_bytes())
    }

    fn jwt(&self, audience: &str, contact: &str, exp: u64) -> String {
        let header = B64.encode(br#"{"typ":"JWT","alg":"ES256"}"#);
        let claims = B64.encode(serde_json::json!({ "aud": audience, "exp": exp, "sub": contact }).to_string());
        let input = format!("{header}.{claims}");
        let sig: Signature = self.key.sign(input.as_bytes());
        format!("{input}.{}", B64.encode(sig.to_bytes()))
    }

    /// The `Authorization` header value for a push service.
    pub fn authorization(&self, endpoint: &str, contact: &str, now: u64) -> Result<String> {
        let u = url::Url::parse(endpoint)?;
        let audience = u.origin().ascii_serialization();
        Ok(format!(
            "vapid t={}, k={}",
            self.jwt(&audience, contact, now + 12 * 3600),
            self.public_b64()
        ))
    }
}

/// Whether `host` is on the list of push services; `*.example.org` covers every name below `example.org`.
fn host_allowed(host: &str, allowed: &[String]) -> bool {
    let host = host.to_ascii_lowercase();
    allowed.iter().any(|a| match a.strip_prefix("*.") {
        Some(parent) => host
            .strip_suffix(parent)
            .is_some_and(|sub| sub.len() > 1 && sub.ends_with('.')),
        None => host == *a,
    })
}

/// Checks a subscription before it is stored and again before anything is sent to it. vibegrant POSTs to
/// the endpoint from inside the cluster network, so it must be a real push service and nothing else: https,
/// default port, no user info, a host name on the list. The texts are shown to the person.
pub fn check_subscription(sub: &PushSubscription, allowed_hosts: &[String]) -> Result<()> {
    if sub.endpoint.len() > 2048 {
        bail!("endpoint must be https and at most 2048 bytes");
    }
    let u = url::Url::parse(&sub.endpoint).map_err(|_| anyhow::anyhow!("endpoint must be https"))?;
    if u.scheme() != "https" {
        bail!("endpoint must be https");
    }
    let Some(url::Host::Domain(host)) = u.host() else {
        bail!("endpoint must be https and belong to a known push service");
    };
    if !u.username().is_empty() || u.password().is_some() || u.port().is_some() || !host_allowed(host, allowed_hosts) {
        bail!("endpoint must be https and belong to a known push service");
    }
    let point = B64.decode(&sub.p256dh).ok().filter(|p| p.len() == 65 && p[0] == 4);
    if !point.is_some_and(|p| PublicKey::from_sec1_bytes(&p).is_ok()) {
        bail!("p256dh must be an uncompressed P-256 point");
    }
    if !B64.decode(&sub.auth).is_ok_and(|a| a.len() == 16) {
        bail!("auth must be 16 bytes");
    }
    Ok(())
}

/// Whether an address is on the public internet, as far as its range tells: no loopback, private,
/// link-local, shared, multicast or reserved range.
pub fn public_address(ip: IpAddr) -> bool {
    fn v4(a: Ipv4Addr) -> bool {
        let o = a.octets();
        !(a.is_unspecified()
            || a.is_loopback()
            || a.is_private()
            || a.is_link_local()
            || a.is_multicast()
            || a.is_broadcast()
            || a.is_documentation()
            || o[0] == 0
            || (o[0] == 100 && (o[1] & 0xc0) == 64) // 100.64.0.0/10, carrier-grade NAT
            || (o[0] == 192 && o[1] == 0 && o[2] == 0) // 192.0.0.0/24
            || (o[0] == 198 && (o[1] & 0xfe) == 18) // 198.18.0.0/15, benchmarking
            || o[0] >= 240)
    }
    match ip {
        IpAddr::V4(a) => v4(a),
        IpAddr::V6(a) => {
            if let Some(mapped) = a.to_ipv4_mapped() {
                return v4(mapped);
            }
            let s = a.segments();
            !(a.is_unspecified()
                || a.is_loopback()
                || a.is_multicast()
                || (s[0] & 0xfe00) == 0xfc00 // unique local
                || (s[0] & 0xffc0) == 0xfe80 // link-local
                || (s[0] == 0x64 && s[1] == 0xff9b) // NAT64, reaches IPv4 hosts
                || (s[0] == 0x2001 && s[1] == 0xdb8)) // documentation
        }
    }
}

/// Name resolution for the push client: a push service's name that resolves to an address inside the
/// network is not connected to.
pub struct PublicOnly;

impl reqwest::dns::Resolve for PublicOnly {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(async move {
            let found: Vec<SocketAddr> = tokio::net::lookup_host((name.as_str(), 0))
                .await?
                .filter(|a| public_address(a.ip()))
                .collect();
            if found.is_empty() {
                return Err("the name has no public address".into());
            }
            Ok(Box::new(found.into_iter()) as reqwest::dns::Addrs)
        })
    }
}

/// The HTTP client for push services. It follows no redirect: the endpoint was checked, the place a
/// redirect names was not.
pub fn client() -> Result<reqwest::Client> {
    let mut b = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none());
    // Behind an outbound proxy the proxy resolves the push service's name, and the proxy itself is usually
    // on a private address; the address filter would only stop the client from reaching its proxy.
    let proxied = ["HTTPS_PROXY", "https_proxy", "ALL_PROXY", "all_proxy"]
        .iter()
        .any(|v| std::env::var(v).is_ok_and(|s| !s.is_empty()));
    if !proxied {
        b = b.dns_resolver(std::sync::Arc::new(PublicOnly));
    }
    Ok(b.build()?)
}

/// One aes128gcm record holds at most 4096 bytes; what does not fit would be refused by the push service.
pub const MAX_PAYLOAD: usize = 3900;

/// Encrypts `payload` for one subscription: the request body with `Content-Encoding: aes128gcm`.
pub fn encrypt(sub: &PushSubscription, payload: &[u8]) -> Result<Vec<u8>> {
    if payload.len() > MAX_PAYLOAD {
        bail!("the notification is too long for one record");
    }
    let ua_public_bytes = B64.decode(&sub.p256dh).context("p256dh")?;
    let ua_public = PublicKey::from_sec1_bytes(&ua_public_bytes).context("p256dh is not a P-256 point")?;
    let auth = B64.decode(&sub.auth).context("auth")?;

    let as_secret = SecretKey::random(&mut rand::rngs::OsRng);
    let as_public = as_secret.public_key().to_encoded_point(false);
    let shared = p256::ecdh::diffie_hellman(as_secret.to_nonzero_scalar(), ua_public.as_affine());

    let mut key_info = b"WebPush: info\0".to_vec();
    key_info.extend_from_slice(&ua_public_bytes);
    key_info.extend_from_slice(as_public.as_bytes());
    let mut ikm = [0u8; 32];
    Hkdf::<Sha256>::new(Some(&auth), shared.raw_secret_bytes())
        .expand(&key_info, &mut ikm)
        .map_err(|_| anyhow::anyhow!("hkdf"))?;

    let mut salt = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut salt);
    let prk = Hkdf::<Sha256>::new(Some(&salt), &ikm);
    let mut cek = [0u8; 16];
    let mut nonce = [0u8; 12];
    prk.expand(b"Content-Encoding: aes128gcm\0", &mut cek)
        .map_err(|_| anyhow::anyhow!("hkdf"))?;
    prk.expand(b"Content-Encoding: nonce\0", &mut nonce)
        .map_err(|_| anyhow::anyhow!("hkdf"))?;

    let mut plain = payload.to_vec();
    plain.push(2); // last (and only) record
    let cipher = Aes128Gcm::new_from_slice(&cek)?
        .encrypt(&Nonce::from(nonce), plain.as_slice())
        .map_err(|_| anyhow::anyhow!("aes-gcm"))?;

    let mut body = Vec::with_capacity(16 + 4 + 1 + 65 + cipher.len());
    body.extend_from_slice(&salt);
    body.extend_from_slice(&4096u32.to_be_bytes());
    body.push(as_public.as_bytes().len() as u8);
    body.extend_from_slice(as_public.as_bytes());
    body.extend_from_slice(&cipher);
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The receiving side of RFC 8291, to check `encrypt` against.
    fn decrypt(ua_secret: &SecretKey, auth: &[u8], body: &[u8]) -> Vec<u8> {
        let salt = &body[..16];
        let idlen = body[20] as usize;
        let as_public_bytes = &body[21..21 + idlen];
        let cipher = &body[21 + idlen..];
        let as_public = PublicKey::from_sec1_bytes(as_public_bytes).unwrap();
        let shared = p256::ecdh::diffie_hellman(ua_secret.to_nonzero_scalar(), as_public.as_affine());
        let ua_public = ua_secret.public_key().to_encoded_point(false);
        let mut key_info = b"WebPush: info\0".to_vec();
        key_info.extend_from_slice(ua_public.as_bytes());
        key_info.extend_from_slice(as_public_bytes);
        let mut ikm = [0u8; 32];
        Hkdf::<Sha256>::new(Some(auth), shared.raw_secret_bytes())
            .expand(&key_info, &mut ikm)
            .unwrap();
        let prk = Hkdf::<Sha256>::new(Some(salt), &ikm);
        let (mut cek, mut nonce) = ([0u8; 16], [0u8; 12]);
        prk.expand(b"Content-Encoding: aes128gcm\0", &mut cek).unwrap();
        prk.expand(b"Content-Encoding: nonce\0", &mut nonce).unwrap();
        let mut plain = Aes128Gcm::new_from_slice(&cek)
            .unwrap()
            .decrypt(&Nonce::from(nonce), cipher)
            .unwrap();
        assert_eq!(plain.pop(), Some(2));
        plain
    }

    #[test]
    fn round_trip() {
        let ua = SecretKey::random(&mut rand::rngs::OsRng);
        let auth = [7u8; 16];
        let sub = PushSubscription {
            endpoint: "https://push.example/x".into(),
            p256dh: B64.encode(ua.public_key().to_encoded_point(false).as_bytes()),
            auth: B64.encode(auth),
            added: 0,
        };
        let body = encrypt(&sub, b"{\"title\":\"hi\"}").unwrap();
        assert_eq!(&body[16..20], &4096u32.to_be_bytes());
        assert_eq!(decrypt(&ua, &auth, &body), b"{\"title\":\"hi\"}");
    }

    fn sub(endpoint: &str) -> PushSubscription {
        let ua = SecretKey::random(&mut rand::rngs::OsRng);
        PushSubscription {
            endpoint: endpoint.into(),
            p256dh: B64.encode(ua.public_key().to_encoded_point(false).as_bytes()),
            auth: B64.encode([7u8; 16]),
            added: 0,
        }
    }

    /// F-09: only real push services are accepted as endpoints.
    #[test]
    fn endpoints_must_be_push_services() {
        let hosts = crate::config::push_hosts(crate::config::PUSH_HOSTS).unwrap();
        for ok in [
            "https://fcm.googleapis.com/fcm/send/abc:def",
            "https://updates.push.services.mozilla.com/wpush/v2/gAAAA",
            "https://web.push.apple.com/QGk",
            "https://wns2-par02p.notify.windows.com/w/?token=BQYAAAD",
        ] {
            check_subscription(&sub(ok), &hosts).unwrap_or_else(|e| panic!("{ok}: {e}"));
        }
        for bad in [
            "http://fcm.googleapis.com/fcm/send/abc",
            "https://kubernetes.default.svc/api/v1/namespaces",
            "https://10.0.0.1/x",
            "https://[::1]/x",
            "https://169.254.169.254/latest/meta-data",
            "https://fcm.googleapis.com:8443/fcm/send/abc",
            "https://user:pw@fcm.googleapis.com/fcm/send/abc",
            "https://fcm.googleapis.com.evil.example/fcm/send/abc",
            "https://evilfcm.googleapis.com/fcm/send/abc",
            "https://push.apple.com/x",
            "https://evilpush.apple.com/x",
            "https://notify.windows.com.evil.example/x",
            "not a url",
        ] {
            assert!(check_subscription(&sub(bad), &hosts).is_err(), "{bad} was accepted");
        }
        let long = format!("https://fcm.googleapis.com/{}", "a".repeat(2100));
        assert!(check_subscription(&sub(&long), &hosts).is_err());
        // An operator's own list replaces the default one.
        let own = crate::config::push_hosts("push.example.org").unwrap();
        assert!(check_subscription(&sub("https://push.example.org/x"), &own).is_ok());
        assert!(check_subscription(&sub("https://fcm.googleapis.com/fcm/send/abc"), &own).is_err());
    }

    #[test]
    fn subscription_keys_are_checked_when_stored() {
        let hosts = crate::config::push_hosts(crate::config::PUSH_HOSTS).unwrap();
        let good = sub("https://fcm.googleapis.com/fcm/send/abc");
        let mut s = good.clone();
        s.p256dh = B64.encode([4u8; 65]); // right length, not on the curve
        assert!(check_subscription(&s, &hosts).is_err());
        let mut s = good.clone();
        s.p256dh = B64.encode([1u8; 16]);
        assert!(check_subscription(&s, &hosts).is_err());
        let mut s = good.clone();
        s.auth = B64.encode([7u8; 15]);
        assert!(check_subscription(&s, &hosts).is_err());
        let mut s = good;
        s.auth = "***".into();
        assert!(check_subscription(&s, &hosts).is_err());
    }

    #[test]
    fn private_and_local_addresses_are_not_public() {
        for a in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "224.0.0.1",
            "255.255.255.255",
            "::1",
            "::",
            "fe80::1",
            "fd00::1",
            "::ffff:10.0.0.1",
            "64:ff9b::a00:1",
        ] {
            assert!(!public_address(a.parse().unwrap()), "{a}");
        }
        for a in ["142.250.74.106", "2a00:1450:400f:80d::200a", "::ffff:142.250.74.106"] {
            assert!(public_address(a.parse().unwrap()), "{a}");
        }
    }

    #[tokio::test]
    async fn the_push_resolver_refuses_local_names() {
        use reqwest::dns::Resolve;
        let name: reqwest::dns::Name = "localhost".parse().unwrap();
        assert!(PublicOnly.resolve(name).await.is_err());
    }

    #[test]
    fn an_overlong_notification_is_refused() {
        assert!(encrypt(&sub("https://fcm.googleapis.com/x"), &vec![b'a'; MAX_PAYLOAD + 1]).is_err());
    }

    #[test]
    fn a_stored_vapid_key_of_the_wrong_size_is_an_error_not_a_panic() {
        assert!(Vapid::from_b64(&B64.encode([1u8; 16])).is_err());
        assert!(Vapid::from_b64("***").is_err());
    }

    #[test]
    fn vapid_header_verifies() {
        use p256::ecdsa::{VerifyingKey, signature::Verifier};
        let v = Vapid::generate();
        let again = Vapid::from_b64(&v.secret_b64()).unwrap();
        assert_eq!(v.public_b64(), again.public_b64());
        let h = v
            .authorization("https://push.example/send/abc", "mailto:x@example.org", 1000)
            .unwrap();
        let t = h.strip_prefix("vapid t=").unwrap().split(", k=").next().unwrap();
        let parts: Vec<&str> = t.split('.').collect();
        let claims: serde_json::Value = serde_json::from_slice(&B64.decode(parts[1]).unwrap()).unwrap();
        assert_eq!(claims["aud"], "https://push.example");
        let sig = Signature::from_slice(&B64.decode(parts[2]).unwrap()).unwrap();
        let vk = VerifyingKey::from_sec1_bytes(&B64.decode(v.public_b64()).unwrap()).unwrap();
        vk.verify(format!("{}.{}", parts[0], parts[1]).as_bytes(), &sig)
            .unwrap();
    }
}
