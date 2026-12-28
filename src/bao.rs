//! OpenBao client: Kubernetes auth login, KV v2 under one prefix, Kubernetes creds and lease revocation.

use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use tokio::sync::Mutex;

use crate::config::Settings;

pub struct Bao {
    http: reqwest::Client,
    addr: String,
    role: String,
    sa_token: std::path::PathBuf,
    kv_mount: String,
    kv_prefix: String,
    token: Mutex<Option<(String, Instant)>>,
    fixed_token: Option<String>,
}

/// What the Kubernetes secrets engine minted.
#[derive(Debug, Clone)]
pub struct Minted {
    pub lease_id: String,
    pub token: String,
    pub service_account: String,
}

impl Bao {
    pub fn new(s: &Settings) -> Result<Self> {
        let mut b = reqwest::Client::builder().timeout(Duration::from_secs(30));
        if let Some(ca) = &s.bao_cacert {
            let pem = std::fs::read(ca).with_context(|| format!("reading {}", ca.display()))?;
            b = b.add_root_certificate(reqwest::Certificate::from_pem(&pem)?);
        }
        Ok(Self {
            http: b.build()?,
            addr: s.bao_addr.trim_end_matches('/').to_owned(),
            role: s.bao_auth_role.clone(),
            sa_token: s.sa_token.clone(),
            kv_mount: s.bao_kv_mount.clone(),
            kv_prefix: s.bao_kv_prefix.clone(),
            token: Mutex::new(None),
            fixed_token: s.bao_token.clone(),
        })
    }

    async fn token(&self) -> Result<String> {
        if let Some(t) = &self.fixed_token {
            return Ok(t.clone());
        }
        let mut t = self.token.lock().await;
        if let Some((tok, until)) = t.as_ref()
            && Instant::now() < *until
        {
            return Ok(tok.clone());
        }
        let jwt = tokio::fs::read_to_string(&self.sa_token)
            .await
            .context("reading the ServiceAccount token")?;
        let r: Value = self
            .http
            .post(format!("{}/v1/auth/kubernetes/login", self.addr))
            .json(&json!({ "role": self.role, "jwt": jwt.trim() }))
            .send()
            .await?
            .error_for_status()
            .context("OpenBao login")?
            .json()
            .await?;
        let tok = r["auth"]["client_token"]
            .as_str()
            .context("no client_token")?
            .to_owned();
        let ttl = r["auth"]["lease_duration"].as_u64().unwrap_or(300);
        // Log in again well before the token ends.
        *t = Some((tok.clone(), Instant::now() + Duration::from_secs(ttl * 2 / 3)));
        Ok(tok)
    }

    async fn call(&self, method: reqwest::Method, path: &str, body: Option<Value>) -> Result<Option<Value>> {
        let tok = self.token().await?;
        let mut req = self
            .http
            .request(method.clone(), format!("{}/v1/{path}", self.addr))
            .header("X-Vault-Token", tok);
        if let Some(b) = body {
            req = req.json(&b);
        }
        let resp = req.send().await?;
        let status = resp.status();
        if status == reqwest::StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if status == reqwest::StatusCode::NO_CONTENT {
            return Ok(Some(Value::Null));
        }
        let text = resp.text().await?;
        if !status.is_success() {
            // OpenBao's errors name paths and reasons, never secrets.
            bail!("OpenBao {method} {path}: {status}: {text}");
        }
        Ok(Some(if text.is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text)?
        }))
    }

    fn kv_data(&self, key: &str) -> String {
        format!("{}/data/{}/{key}", self.kv_mount, self.kv_prefix)
    }

    fn kv_meta(&self, key: &str) -> String {
        format!("{}/metadata/{}/{key}", self.kv_mount, self.kv_prefix)
    }

    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        match self.call(reqwest::Method::GET, &self.kv_data(key), None).await? {
            Some(v) => Ok(Some(serde_json::from_value(v["data"]["data"]["v"].clone())?)),
            None => Ok(None),
        }
    }

    pub async fn put<T: Serialize>(&self, key: &str, value: &T) -> Result<()> {
        // Everything under one field keeps nested types intact.
        self.call(
            reqwest::Method::POST,
            &self.kv_data(key),
            Some(json!({ "data": { "v": value } })),
        )
        .await?;
        Ok(())
    }

    pub async fn delete(&self, key: &str) -> Result<()> {
        self.call(reqwest::Method::DELETE, &self.kv_meta(key), None).await?;
        Ok(())
    }

    /// Keys directly under `dir` (without the trailing slash of sub-directories).
    pub async fn list(&self, dir: &str) -> Result<Vec<String>> {
        let list = reqwest::Method::from_bytes(b"LIST").expect("LIST is a valid method");
        match self.call(list, &self.kv_meta(dir), None).await? {
            Some(v) => Ok(v["data"]["keys"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|k| k.as_str())
                        .map(|k| k.trim_end_matches('/').to_owned())
                        .collect()
                })
                .unwrap_or_default()),
            None => Ok(vec![]),
        }
    }

    pub async fn mint(&self, role: &str, namespace: &str, cluster_wide: bool, ttl: Duration) -> Result<Minted> {
        let v = self
            .call(
                reqwest::Method::POST,
                &format!("kubernetes/creds/{role}"),
                Some(json!({
                    "kubernetes_namespace": namespace,
                    "cluster_role_binding": cluster_wide,
                    "ttl": format!("{}s", ttl.as_secs()),
                })),
            )
            .await?
            .context("the Kubernetes role does not exist")?;
        Ok(Minted {
            lease_id: v["lease_id"].as_str().context("no lease_id")?.to_owned(),
            token: v["data"]["service_account_token"]
                .as_str()
                .context("no token")?
                .to_owned(),
            service_account: v["data"]["service_account_name"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
        })
    }

    pub async fn revoke(&self, lease_id: &str) -> Result<()> {
        self.call(
            reqwest::Method::PUT,
            "sys/leases/revoke",
            Some(json!({ "lease_id": lease_id })),
        )
        .await?;
        Ok(())
    }
}
