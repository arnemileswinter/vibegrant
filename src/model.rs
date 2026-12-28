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
    Revoked,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Approval {
    pub person: String,
    pub at: u64,
    pub grant_hash: String,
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
    #[serde(default)]
    pub lease_id: Option<String>,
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
}

/// A one-time enrolment code an administrator writes with the root credential.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Enrolment {
    pub code: String,
    /// Unix seconds.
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
        };
        assert!(l.usable(50));
        assert!(!l.usable(100));
        assert!(!Link { used: 1, ..l.clone() }.usable(50));
        assert!(!Link { revoked: true, ..l }.usable(50));
    }
}
