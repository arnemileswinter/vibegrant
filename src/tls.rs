//! TLS for the public name with ACME TLS-ALPN-01, so vibegrant needs only port 443 and works behind a
//! TLS-passthrough proxy. Account and certificate are kept in OpenBao KV.

use std::sync::Arc;

use async_trait::async_trait;
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use rustls_acme::{AccountCache, CertCache};

use crate::{bao::Bao, model::sha256_hex};

pub struct BaoCache(pub Arc<Bao>);

fn key(kind: &str, parts: &[String], directory: &str) -> String {
    format!(
        "acme/{kind}-{}",
        &sha256_hex(format!("{}|{directory}", parts.join(",")).as_bytes())[..32]
    )
}

#[async_trait]
impl CertCache for BaoCache {
    type EC = anyhow::Error;

    async fn load_cert(&self, domains: &[String], directory_url: &str) -> Result<Option<Vec<u8>>, Self::EC> {
        Ok(
            match self.0.get::<String>(&key("cert", domains, directory_url)).await? {
                Some(s) => Some(B64.decode(s)?),
                None => None,
            },
        )
    }

    async fn store_cert(&self, domains: &[String], directory_url: &str, cert: &[u8]) -> Result<(), Self::EC> {
        self.0
            .put(&key("cert", domains, directory_url), &B64.encode(cert))
            .await
    }
}

#[async_trait]
impl AccountCache for BaoCache {
    type EA = anyhow::Error;

    async fn load_account(&self, contact: &[String], directory_url: &str) -> Result<Option<Vec<u8>>, Self::EA> {
        Ok(
            match self.0.get::<String>(&key("account", contact, directory_url)).await? {
                Some(s) => Some(B64.decode(s)?),
                None => None,
            },
        )
    }

    async fn store_account(&self, contact: &[String], directory_url: &str, account: &[u8]) -> Result<(), Self::EA> {
        self.0
            .put(&key("account", contact, directory_url), &B64.encode(account))
            .await
    }
}
