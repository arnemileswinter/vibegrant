//! OpenBao client: Kubernetes auth login, KV v2 under one prefix, Kubernetes creds and lease revocation.

use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use reqwest::{Method, Url};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use tokio::sync::Mutex;

use crate::{
    config::Settings,
    metrics::{self, Op, Outcome},
};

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

/// OpenBao answered, and not with success.
#[derive(Debug)]
pub struct Answered {
    pub status: u16,
    pub text: String,
    method: String,
    path: String,
}

impl std::fmt::Display for Answered {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self {
            status,
            text,
            method,
            path,
        } = self;
        match reqwest::StatusCode::from_u16(*status) {
            Ok(s) => write!(f, "OpenBao {method} {path}: {s}: {text}"),
            Err(_) => write!(f, "OpenBao {method} {path}: {status}: {text}"),
        }
    }
}

impl std::error::Error for Answered {}

/// OpenBao took the call and did not answer in time. What was asked for may still happen.
#[derive(Debug)]
pub struct Unanswered(String);

impl std::fmt::Display for Unanswered {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unanswered {}

/// Why OpenBao, reachable and answering, did not do what its Kubernetes engine was asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineFault {
    /// The API server refused the engine's own credential.
    Credential,
    /// The engine failed in another way.
    Engine,
    /// OpenBao refused the call: the role's limits, or no such role.
    Refused,
    /// vibegrant's own policy does not allow the call.
    Denied,
    /// OpenBao has no Kubernetes engine at the path.
    Missing,
    /// OpenBao did not answer in time; the engine may still be at work.
    Unanswered,
    /// The answer lacks what a mint must return.
    Malformed,
}

impl EngineFault {
    /// Whether the next call to the engine will fail the same way, whatever it asks for. Any other failure
    /// of the engine may concern the one namespace or object that was asked for.
    pub fn stands(self) -> bool {
        self == Self::Credential
    }

    fn hint(self) -> &'static str {
        match self {
            Self::Credential => {
                "the API server refused the credential of OpenBao's Kubernetes engine. If kubernetes/config has \
                 no service_account_jwt, the engine uses the token of OpenBao's pod and keeps the one it read \
                 when it built its client; a write to kubernetes/config makes it read the current one, and \
                 VG_BAO_ENGINE_RESET lets vibegrant do that write. If a service_account_jwt is set, it is no \
                 longer valid. See the README, 'OpenBao'."
            }
            Self::Engine => "OpenBao's Kubernetes engine failed; its own text precedes this.",
            Self::Refused => "OpenBao refused the call; its reason precedes this. The limits of the role decide.",
            Self::Denied => "vibegrant's OpenBao policy does not allow this call.",
            Self::Missing => "OpenBao has no Kubernetes engine at kubernetes/; vibegrant expects it at that path.",
            Self::Unanswered => {
                "OpenBao did not answer in time. If it created the access after all, nobody received it, and \
                 it ends with its lease."
            }
            Self::Malformed => "OpenBao's answer is not that of its Kubernetes engine.",
        }
    }
}

impl std::fmt::Display for EngineFault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Credential => "credential",
            Self::Engine => "engine",
            Self::Refused => "refused",
            Self::Denied => "denied",
            Self::Missing => "missing",
            Self::Unanswered => "unanswered",
            Self::Malformed => "malformed",
        })
    }
}

/// What an answer from OpenBao's Kubernetes engine means. `None`: OpenBao itself is not available (sealed,
/// or a proxy in front of it answered), which is no fault of the engine.
pub fn engine_fault(status: u16, text: &str) -> Option<EngineFault> {
    match status {
        502..=504 => None,
        // The engine passes on the text of its Kubernetes client.
        500 if text.contains("Unauthorized") => Some(EngineFault::Credential),
        500..=599 => Some(EngineFault::Engine),
        400 => Some(EngineFault::Refused),
        403 => Some(EngineFault::Denied),
        404 | 405 => Some(EngineFault::Missing),
        _ => None,
    }
}

/// OpenBao was reached, but vibegrant holds no minted access. For the log only.
#[derive(Debug)]
pub struct MintFailed {
    pub fault: EngineFault,
    text: String,
}

impl std::fmt::Display for MintFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.text.trim_end(), self.fault.hint())
    }
}

impl std::error::Error for MintFailed {}

/// The engine fault behind a failed revocation, if OpenBao answered with one. OpenBao answers 400 with the
/// engine's text when the engine could not delete what a lease stands for.
pub fn revoke_fault(e: &anyhow::Error) -> Option<EngineFault> {
    let a = e.downcast_ref::<Answered>()?;
    match a.status {
        400 | 500 if a.text.contains("Unauthorized") => Some(EngineFault::Credential),
        400 | 500 if a.text.contains("failed to revoke") => Some(EngineFault::Engine),
        _ => None,
    }
}

/// How long OpenBao may take to answer.
const PATIENCE: Duration = Duration::from_secs(if cfg!(test) { 2 } else { 30 });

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

/// What a call asks of OpenBao, from its method and path: the paths of the Kubernetes engine and of the
/// leases, or else an entry of the KV store.
fn op(method: &Method, path: &str) -> Op {
    if path.contains("/v1/kubernetes/creds/") {
        Op::Mint
    } else if path.ends_with("/v1/sys/leases/revoke") {
        Op::Revoke
    } else if path.ends_with("/v1/kubernetes/config") {
        Op::EngineReset
    } else {
        match method.as_str() {
            "GET" => Op::KvRead,
            "LIST" => Op::KvList,
            "DELETE" => Op::KvDelete,
            _ => Op::KvWrite,
        }
    }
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
        let mut b = reqwest::Client::builder().timeout(PATIENCE);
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
        let started = Instant::now();
        let sent = self
            .http
            .post(self.url(["auth", "kubernetes", "login"])?)
            .json(&json!({ "role": self.role, "jwt": jwt.trim() }))
            .send()
            .await;
        let status = sent.as_ref().ok().map(|r| r.status().as_u16());
        metrics::global().openbao(Op::Login, Outcome::of(status), started.elapsed());
        let r: Value = sent?.error_for_status().context("OpenBao login")?.json().await?;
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
        let op = op(&method, url.path());
        let started = Instant::now();
        let mut status = None;
        let answer = self.answer(method, url, body, &mut status).await;
        let outcome = match &answer {
            Ok(_) => Outcome::Ok,
            Err(e) if e.is::<Conflict>() => Outcome::Conflict,
            Err(_) => Outcome::of(status),
        };
        metrics::global().openbao(op, outcome, started.elapsed());
        answer
    }

    /// `call` itself; `answered` is set to the status as soon as OpenBao has answered with one.
    async fn answer(
        &self,
        method: Method,
        url: Url,
        body: Option<Value>,
        answered: &mut Option<u16>,
    ) -> Result<Option<Value>> {
        let tok = self.token().await?;
        let path = url.path().to_owned();
        let mut req = self.http.request(method.clone(), url).header("X-Vault-Token", tok);
        if let Some(b) = body {
            req = req.json(&b);
        }
        // reqwest's own error text names the URL; the path is enough.
        let resp = req.send().await.map_err(|e| {
            let unanswered = e.is_timeout() && !e.is_connect();
            let text = format!("OpenBao {method} {path}: {}", e.without_url());
            if unanswered {
                Unanswered(text).into()
            } else {
                anyhow!(text)
            }
        })?;
        let status = resp.status();
        *answered = Some(status.as_u16());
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
            return Err(Answered {
                status: status.as_u16(),
                text,
                method: method.to_string(),
                path,
            }
            .into());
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
        let answer = self
            .call(
                Method::POST,
                self.url(["kubernetes", "creds", role])?,
                Some(json!({
                    "kubernetes_namespace": namespace,
                    "cluster_role_binding": cluster_wide,
                    "ttl": format!("{}s", ttl.as_secs()),
                })),
            )
            .await;
        let failed = |fault, text: String| MintFailed { fault, text };
        let v = match answer {
            Ok(v) => v.unwrap_or(Value::Null),
            Err(e) => {
                let fault = match e.downcast_ref::<Answered>() {
                    Some(a) => engine_fault(a.status, &a.text),
                    None => e.is::<Unanswered>().then_some(EngineFault::Unanswered),
                };
                return Err(match fault {
                    Some(fault) => failed(fault, format!("{e:#}")).into(),
                    None => e,
                });
            }
        };
        let malformed = |what: &str| failed(EngineFault::Malformed, format!("OpenBao minted {what}"));
        Ok(Minted {
            lease_id: v["lease_id"]
                .as_str()
                .ok_or_else(|| malformed("no lease_id"))?
                .to_owned(),
            token: v["data"]["service_account_token"]
                .as_str()
                .ok_or_else(|| malformed("no token"))?
                .to_owned(),
            service_account: v["data"]["service_account_name"]
                .as_str()
                .unwrap_or_default()
                .to_owned(),
            lease_secs: v["lease_duration"].as_u64().filter(|s| *s > 0),
        })
    }

    /// Makes the Kubernetes engine build its client anew, and with it read the token of OpenBao's pod again.
    /// The write names no value: OpenBao keeps every value of `kubernetes/config` that a write leaves out.
    pub async fn reset_engine(&self) -> Result<()> {
        self.call(Method::POST, self.url(["kubernetes", "config"])?, Some(json!({})))
            .await?;
        Ok(())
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

    /// Whether OpenBao is there for vibegrant: reachable, unsealed, and accepting vibegrant's login and a
    /// read of its storage. The entry that is read is the one `State::new` reads first; its value is not
    /// looked at.
    pub async fn ready(&self) -> Result<()> {
        self.call(Method::GET, self.kv_url("data", "state/vapid")?, None)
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
    fn a_call_is_named_by_what_it_asks_for() {
        let b = bao("https://bao.example/openbao", "vibegrant").unwrap();
        let list = Method::from_bytes(b"LIST").unwrap();
        let kv = b.kv_url("data", "requests/abc").unwrap();
        let creds = b.url(["kubernetes", "creds", "vibegrant-read"]).unwrap();
        let revoke = b.url(["sys", "leases", "revoke"]).unwrap();
        let config = b.url(["kubernetes", "config"]).unwrap();
        for (method, url, named) in [
            (Method::GET, &kv, Op::KvRead),
            (Method::POST, &kv, Op::KvWrite),
            (Method::DELETE, &kv, Op::KvDelete),
            (list, &kv, Op::KvList),
            (Method::POST, &creds, Op::Mint),
            (Method::PUT, &revoke, Op::Revoke),
            (Method::POST, &config, Op::EngineReset),
        ] {
            assert_eq!(op(&method, url.path()), named, "{method} {url}");
        }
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

    #[test]
    fn an_answer_of_the_engine_is_told_apart_from_openbao_being_unavailable() {
        let unauthorized = r#"{"errors":["1 error occurred:\n\t* failed to create RoleBinding/ClusterRoleBinding 'x' for y: Unauthorized\n\n"]}"#;
        assert_eq!(engine_fault(500, unauthorized), Some(EngineFault::Credential));
        assert_eq!(
            engine_fault(500, r#"{"errors":["namespaces \"shop\" not found"]}"#),
            Some(EngineFault::Engine)
        );
        assert_eq!(engine_fault(400, unauthorized), Some(EngineFault::Refused));
        assert_eq!(engine_fault(403, "permission denied"), Some(EngineFault::Denied));
        assert_eq!(engine_fault(404, "no handler for route"), Some(EngineFault::Missing));
        for unavailable in [502, 503, 504] {
            assert_eq!(engine_fault(unavailable, unauthorized), None, "{unavailable}");
        }
        // Only a fault that does not depend on what was asked stands for the next call too.
        use EngineFault::*;
        assert!(Credential.stands());
        for f in [Engine, Refused, Denied, Missing, Unanswered, Malformed] {
            assert!(!f.stands(), "{f}");
        }
    }

    #[test]
    fn an_answered_error_reads_in_the_log_as_before() {
        let e = Answered {
            status: 500,
            text: "x".into(),
            method: "POST".into(),
            path: "/v1/kubernetes/creds/r".into(),
        };
        assert_eq!(
            e.to_string(),
            "OpenBao POST /v1/kubernetes/creds/r: 500 Internal Server Error: x"
        );
    }
}
