//! Web Push: message encryption (RFC 8291, aes128gcm) and VAPID (RFC 8292).

use aes_gcm::{Aes128Gcm, KeyInit, Nonce, aead::Aead};
use anyhow::{Context, Result};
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
        let bytes = B64.decode(secret)?;
        Ok(Self {
            key: SigningKey::from_bytes(bytes.as_slice().into())?,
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

/// Encrypts `payload` for one subscription: the request body with `Content-Encoding: aes128gcm`.
pub fn encrypt(sub: &PushSubscription, payload: &[u8]) -> Result<Vec<u8>> {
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
        };
        let body = encrypt(&sub, b"{\"title\":\"hi\"}").unwrap();
        assert_eq!(&body[16..20], &4096u32.to_be_bytes());
        assert_eq!(decrypt(&ua, &auth, &body), b"{\"title\":\"hi\"}");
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
