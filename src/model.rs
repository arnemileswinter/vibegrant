//! What vibegrant keeps in OpenBao KV.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn sha256_hex(data: &[u8]) -> String {
    hex(&Sha256::digest(data))
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn random_token(bytes: usize) -> String {
    use base64::Engine;
    use rand::RngCore;
    let mut b = vec![0u8; bytes];
    rand::rngs::OsRng.fill_bytes(&mut b);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}

fn url_safe(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A request ID as `random_token(12)` makes it. IDs arrive in URLs; only this shape ever reaches storage, so
/// an ID can name one record and nothing else (no `/`, `..`, `?` or `#`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(String);

impl RequestId {
    pub fn parse(s: &str) -> Option<Self> {
        url_safe(s, 16).then(|| Self(s.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for RequestId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A link ID: the SHA-256 of the link's secret, 64 lower-case hex digits.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LinkId(String);

impl LinkId {
    pub fn parse(s: &str) -> Option<Self> {
        (s.len() == 64 && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
            .then(|| Self(s.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for LinkId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// A link secret as `random_token(32)` makes it. It has no `Debug` or `Display`: it must not reach a log.
pub struct LinkSecret(String);

impl LinkSecret {
    pub fn parse(s: &str) -> Option<Self> {
        url_safe(s, 43).then(|| Self(s.to_owned()))
    }

    pub fn id(&self) -> LinkId {
        LinkId(sha256_hex(self.0.as_bytes()))
    }
}

/// A grant link. Stored under the hash of its secret, so KV never holds the secret itself.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Link {
    pub id: String,
    pub created_by: String,
    pub created: u64,
    pub expires: u64,
    pub entitlements: Vec<String>,
    pub max_requests: u32,
    pub used: u32,
    #[serde(default)]
    pub revoked: bool,
    /// Who closed the link, and when. Absent on links that were closed before these fields existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_at: Option<u64>,
}

impl Link {
    pub fn usable(&self, at: u64) -> bool {
        !self.revoked && at < self.expires && self.used < self.max_requests
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pending,
    Approved,
    Denied,
    Expired,
    /// Revocation was asked for: the proxy refuses the grant, the OpenBao lease is not yet revoked. Never
    /// loaded as live again; the sweep retries the lease until it is `Revoked`.
    Revoking,
    Revoked,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Approval {
    pub person: String,
    pub at: u64,
    pub grant_hash: String,
    /// The passkey assertion that was verified for this approval; absent on records from before it was kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<Evidence>,
}

/// What the approver's passkey produced, kept so that an auditor can check it later against the enrolled
/// public key (the signature covers `authenticator_data || SHA-256(client_data_json)`, and the client data
/// names the challenge). It shows that this passkey answered this challenge with user verification. That the
/// challenge was issued for `grant_hash` is vibegrant's own record: the challenge is random, not derived
/// from the grant. All values base64url, as the browser sent them.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Evidence {
    pub credential_id: String,
    pub challenge: String,
    pub authenticator_data: String,
    pub client_data_json: String,
    pub signature: String,
}

/// What exactly is minted; approvals are bound to its hash.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Grant {
    pub request: String,
    pub entitlement: String,
    /// Empty for cluster-wide grants.
    pub namespace: String,
    pub ttl_secs: u64,
    pub key_fingerprint: String,
}

impl Grant {
    pub fn hash(&self) -> String {
        sha256_hex(serde_json::to_string(self).expect("a grant serializes").as_bytes())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Request {
    pub id: String,
    pub link: String,
    pub created: u64,
    pub reason: String,
    pub public_key_pem: String,
    pub grant: Grant,
    pub status: Status,
    #[serde(default)]
    pub approvals: Vec<Approval>,
    #[serde(default)]
    pub denied_by: Option<String>,
    /// Why it was denied when no person decided this request itself: `link_revoked`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub denied_reason: Option<String>,
    /// When it was denied. Absent on requests that were denied before this field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub denied_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_by: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_at: Option<u64>,
    #[serde(default)]
    pub lease_id: Option<String>,
    /// When OpenBao confirmed that the lease is gone, and with it the ServiceAccount and its binding.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lease_ended: Option<u64>,
    #[serde(default)]
    pub service_account: Option<String>,
    /// SHA-256 of the minted token, for the proxy; the token itself is not kept.
    #[serde(default)]
    pub token_hash: Option<String>,
    #[serde(default)]
    pub expires: Option<u64>,
    /// The kubeconfig encrypted to the agent's key, until it is fetched once.
    #[serde(default)]
    pub sealed: Option<String>,
    #[serde(default)]
    pub delivered: bool,
    /// How long the agent asked for. An approver can shorten `grant.ttl_secs`; this keeps what was asked, for
    /// the record. Absent on requests stored before this field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_ttl_secs: Option<u64>,
}

impl Request {
    /// The grant ran out, and OpenBao has not confirmed yet that what it created for it is gone.
    pub fn lease_left(&self) -> bool {
        self.status == Status::Expired && self.lease_id.is_some() && self.lease_ended.is_none()
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PersonState {
    #[serde(default)]
    pub passkeys: Vec<webauthn_rs::prelude::Passkey>,
    #[serde(default)]
    pub push: Vec<PushSubscription>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PushSubscription {
    pub endpoint: String,
    /// Base64url, as the browser gives them.
    pub p256dh: String,
    pub auth: String,
    /// Unix seconds; 0 on subscriptions from before this was kept.
    #[serde(default)]
    pub added: u64,
}

/// A one-time enrolment code an administrator writes with the root credential.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Enrolment {
    pub code: String,
    /// Unix seconds. vibegrant sets it to 0 the moment a passkey is being stored for this code, so that a
    /// code works once.
    pub expires: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grant_hash_changes_with_any_field() {
        let g = Grant {
            request: "r".into(),
            entitlement: "read".into(),
            namespace: String::new(),
            ttl_secs: 3600,
            key_fingerprint: "k".into(),
        };
        let mut h = g.clone();
        h.ttl_secs = 7200;
        assert_ne!(g.hash(), h.hash());
        assert_eq!(g.hash(), g.clone().hash());
    }

    #[test]
    fn identifiers_have_one_shape() {
        let id = random_token(12);
        assert_eq!(RequestId::parse(&id).unwrap().as_str(), id);
        for bad in [
            "",
            "short",
            "../state/vapid",
            "aaaaaaaaaaaaaaa/",
            "aaaaaaaaaaaaaaa?",
            "aaaaaaaaaaaaaaa#",
        ] {
            assert!(RequestId::parse(bad).is_none(), "{bad}");
        }
        assert!(RequestId::parse(&format!("{id}?version=1")).is_none());
        assert!(RequestId::parse(&format!("{id}%2F")).is_none());

        let secret = random_token(32);
        let link = LinkSecret::parse(&secret).unwrap().id();
        assert_eq!(link.as_str(), sha256_hex(secret.as_bytes()));
        assert!(LinkSecret::parse("no-such-link").is_none());
        assert!(LinkSecret::parse(&format!("{}/", &secret[..42])).is_none());
        assert!(LinkId::parse(link.as_str()).is_some());
        assert!(LinkId::parse(&"A".repeat(64)).is_none());
        assert!(LinkId::parse(&format!("{}?", &link.as_str()[..63])).is_none());
    }

    #[test]
    fn link_usability() {
        let l = Link {
            id: "x".into(),
            created_by: "alice".into(),
            created: 0,
            expires: 100,
            entitlements: vec![],
            max_requests: 1,
            used: 0,
            revoked: false,
            revoked_by: None,
            revoked_at: None,
        };
        assert!(l.usable(50));
        assert!(!l.usable(100));
        assert!(!Link { used: 1, ..l.clone() }.usable(50));
        assert!(!Link { revoked: true, ..l }.usable(50));
    }
}
