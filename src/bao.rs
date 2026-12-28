//! OpenBao client: Kubernetes auth login, KV v2 under one prefix, Kubernetes creds and lease revocation.

use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use reqwest::{Method, Url};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use tokio::sync::Mutex;

use crate::config::Settings;

pub struct Bao {
    http: reqwest::Client,
    addr: Url,
    role: String,
    sa_token: std::path::PathBuf,
    kv_mount: Vec<String>,
    kv_prefix: Vec<String>,
    token: Mutex<Option<(String, Instant)>>,
    fixed_token: Option<String>,
}

/// What the Kubernetes secrets engine minted.
#[derive(Debug, Clone)]
pub struct Minted {
    pub lease_id: String,
    pub token: String,
    pub service_account: String,
    /// How long OpenBao says the lease lasts, in seconds, when it says so.
    pub lease_secs: Option<u64>,
}

/// A check-and-set write was refused: the entry changed after it was read.
#[derive(Debug)]
pub struct Conflict;

impl std::fmt::Display for Conflict {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the KV entry changed since it was read")
    }
}

impl std::error::Error for Conflict {}

/// One path segment of an OpenBao URL. OpenBao decodes percent-encoding before it routes, so encoding is not
/// enough: a segment that could change the path, or start a query or fragment, is refused outright.
pub fn segment_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 255
        && s != "."
        && s != ".."
        && !s
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\' | '?' | '#' | '%'))
}

fn segments(path: &str, what: &str) -> Result<Vec<String>> {
    let out: Vec<String> = path.trim_matches('/').split('/').map(str::to_owned).collect();
    if !out.iter().all(|s| segment_ok(s)) {
        bail!("{what}: {path} is not a usable path");
    }
    Ok(out)
}

impl Bao {
    pub fn new(s: &Settings) -> Result<Self> {
        let mut b = reqwest::Client::builder().timeout(Duration::from_secs(30));
        if let Some(ca) = &s.bao_cacert {
            let pem = std::fs::read(ca).with_context(|| format!("reading {}", ca.display()))?;
            b = b.add_root_certificate(reqwest::Certificate::from_pem(&pem)?);
        }
        let addr: Url = s.bao_addr.parse().context("VG_BAO_ADDR")?;
        if addr.cannot_be_a_base() || addr.query().is_some() || addr.fragment().is_some() {
            bail!("VG_BAO_ADDR must be a plain http(s) URL");
        }
        Ok(Self {
            http: b.build()?,
            addr,
            role: s.bao_auth_role.clone(),
            sa_token: s.sa_token.clone(),
            kv_mount: segments(&s.bao_kv_mount, "VG_BAO_KV_MOUNT")?,
            kv_prefix: segments(&s.bao_kv_prefix, "VG_BAO_KV_PREFIX")?,
            token: Mutex::new(None),
            fixed_token: s.bao_token.clone(),
        })
    }

    /// `<addr>/v1/<segments>`, built segment by segment and never by formatting a string: whatever a segment
    /// holds, it stays one segment or is refused.
    fn url<'a>(&self, path: impl IntoIterator<Item = &'a str>) -> Result<Url> {
        let mut u = self.addr.clone();
        {
            let mut p = u.path_segments_mut().map_err(|_| anyhow!("VG_BAO_ADDR"))?;
            p.pop_if_empty().push("v1");
            for s in path {
                if !segment_ok(s) {
                    bail!("refusing an OpenBao path with an unusable segment");
                }
                p.push(s);
            }
        }
        Ok(u)
    }

    /// The URL of a KV entry. `key` is `<directory>/<name>` (or a directory alone, to list it); the name is
    /// one segment, so it cannot reach another entry.
    fn kv_url(&self, kind: &str, key: &str) -> Result<Url> {
        let (dir, name) = match key.split_once('/') {
            Some((d, n)) => (d, Some(n)),
            None => (key, None),
        };
        self.url(
            self.kv_mount
                .iter()
                .map(String::as_str)
                .chain([kind])
                .chain(self.kv_prefix.iter().map(String::as_str))
                .chain([dir])
                .chain(name),
        )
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
            .post(self.url(["auth", "kubernetes", "login"])?)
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

    /// `Ok(None)` means "not there", and only a read or a list can say that: a 404 to a write, a mint or a
    /// revocation is a wrong mount or path, and must not pass for success.
    async fn call(&self, method: Method, url: Url, body: Option<Value>) -> Result<Option<Value>> {
        let tok = self.token().await?;
        let path = url.path().to_owned();
        let mut req = self.http.request(method.clone(), url).header("X-Vault-Token", tok);
        if let Some(b) = body {
            req = req.json(&b);
        }
        // reqwest's own error text names the URL; the path is enough.
        let resp = req
            .send()
            .await
            .map_err(|e| anyhow!("OpenBao {method} {path}: {}", e.without_url()))?;
        let status = resp.status();
        if status == reqwest::StatusCode::NOT_FOUND && (method == Method::GET || method.as_str() == "LIST") {
            return Ok(None);
        }
        if status == reqwest::StatusCode::NO_CONTENT {
            return Ok(Some(Value::Null));
        }
        let text = resp
            .text()
            .await
            .map_err(|e| anyhow!("OpenBao {method} {path}: {}", e.without_url()))?;
        if status == reqwest::StatusCode::BAD_REQUEST && text.contains("check-and-set") {
            return Err(Conflict.into());
        }
        if !status.is_success() {
            // OpenBao's errors name paths and reasons, never secrets. They go to the log, not to a client.
            bail!("OpenBao {method} {path}: {status}: {text}");
        }
        Ok(Some(if text.is_empty() {
            Value::Null
        } else {
            serde_json::from_str(&text).map_err(|_| anyhow!("OpenBao {method} {path}: the answer is not JSON"))?
        }))
    }

    /// serde's own message quotes the value it could not use, and a value here can be a key; say only where.
    fn decode<T: DeserializeOwned>(key: &str, v: &Value) -> Result<T> {
        serde_json::from_value(v["data"]["data"]["v"].clone()).map_err(|e| {
            anyhow!(
                "KV entry {key} does not have the expected shape ({:?} error)",
                e.classify()
            )
        })
    }

    pub async fn get<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        Ok(self.get_versioned(key).await?.map(|(t, _)| t))
    }

    /// The entry and its KV version, for a later `put_cas`.
    pub async fn get_versioned<T: DeserializeOwned>(&self, key: &str) -> Result<Option<(T, u64)>> {
        match self.call(Method::GET, self.kv_url("data", key)?, None).await? {
            Some(v) => {
                let version = v["data"]["metadata"]["version"]
                    .as_u64()
                    .with_context(|| format!("KV entry {key} has no version"))?;
                Ok(Some((Self::decode(key, &v)?, version)))
            }
            None => Ok(None),
        }
    }

    /// Writes whatever is there. Only for entries with a single writer (the VAPID key, the ACME cache).
    pub async fn put<T: Serialize>(&self, key: &str, value: &T) -> Result<()> {
        // Everything under one field keeps nested types intact.
        self.call(
            Method::POST,
            self.kv_url("data", key)?,
            Some(json!({ "data": { "v": value } })),
        )
        .await?;
        Ok(())
    }

    /// Writes only if the entry is still at `version` (0: only if it does not exist), so that a
    /// read-modify-write never starts from anything but the newest state. Returns the new version;
    /// the error is `Conflict` when someone else wrote first.
    pub async fn put_cas<T: Serialize>(&self, key: &str, value: &T, version: u64) -> Result<u64> {
        let v = self
            .call(
                Method::POST,
                self.kv_url("data", key)?,
                Some(json!({ "options": { "cas": version }, "data": { "v": value } })),
            )
            .await?;
        Ok(v.and_then(|v| v["data"]["version"].as_u64()).unwrap_or(version + 1))
    }

    pub async fn delete(&self, key: &str) -> Result<()> {
        self.call(Method::DELETE, self.kv_url("metadata", key)?, None).await?;
        Ok(())
    }

    /// Keys directly under `dir` (without the trailing slash of sub-directories).
    pub async fn list(&self, dir: &str) -> Result<Vec<String>> {
        let list = Method::from_bytes(b"LIST").expect("LIST is a valid method");
        match self.call(list, self.kv_url("metadata", dir)?, None).await? {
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
                Method::POST,
                self.url(["kubernetes", "creds", role])?,
                Some(json!({
                    "kubernetes_namespace": namespace,
                    "cluster_role_binding": cluster_wide,
                    "ttl": format!("{}s", ttl.as_secs()),
                })),
            )
            .await?
            .context("OpenBao minted nothing")?;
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
            lease_secs: v["lease_duration"].as_u64().filter(|s| *s > 0),
        })
    }

    pub async fn revoke(&self, lease_id: &str) -> Result<()> {
        self.call(
            Method::PUT,
            self.url(["sys", "leases", "revoke"])?,
            Some(json!({ "lease_id": lease_id })),
        )
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bao(addr: &str, prefix: &str) -> Result<Bao> {
        let mut s = crate::config::tests::settings();
        s.bao_addr = addr.into();
        s.bao_kv_prefix = prefix.into();
        Bao::new(&s)
    }

    #[test]
    fn kv_urls_are_built_from_segments() {
        let b = bao("https://bao.example:8200", "teams/vibegrant").unwrap();
        assert_eq!(
            b.kv_url("data", "requests/abc").unwrap().as_str(),
            "https://bao.example:8200/v1/kv/data/teams/vibegrant/requests/abc"
        );
        assert_eq!(
            b.kv_url("metadata", "links").unwrap().as_str(),
            "https://bao.example:8200/v1/kv/metadata/teams/vibegrant/links"
        );
        // A base path and a trailing slash in the address are kept, not doubled.
        let b = bao("https://bao.example/openbao/", "vibegrant").unwrap();
        assert_eq!(
            b.kv_url("data", "persons/alice").unwrap().path(),
            "/openbao/v1/kv/data/vibegrant/persons/alice"
        );
        // Spaces and letters outside ASCII are encoded, as before.
        assert!(b.kv_url("data", "persons/Zoë Ødegård").is_ok());
    }

    /// F-01, F-02: no key can leave its directory or carry a query or a fragment.
    #[test]
    fn keys_that_could_select_another_entry_are_refused() {
        let b = bao("https://bao.example", "vibegrant").unwrap();
        for name in [
            "../state/vapid",
            "..",
            ".",
            "",
            "a/b",
            "a/../b",
            "abc?version=1",
            "abc#x",
            "abc%2Fdef",
            "abc%3Fversion=1",
            "a\\b",
            "a\nb",
        ] {
            assert!(
                b.kv_url("data", &format!("requests/{name}")).is_err(),
                "{name:?} was accepted"
            );
        }
        assert!(b.url(["kubernetes", "creds", "vibegrant-read/../../sys"]).is_err());
        assert!(bao("https://bao.example", "../other").is_err());
        assert!(bao("https://bao.example/?x=1", "vibegrant").is_err());
    }
}
