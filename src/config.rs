use std::{collections::BTreeMap, path::PathBuf, time::Duration};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

/// Process settings, all from the environment.
#[derive(Clone, Debug)]
pub struct Settings {
    /// Public origin, e.g. `https://grant.example.org`; also the passkey relying party.
    pub public_url: url::Url,
    pub listen: String,
    /// `acme` (TLS-ALPN-01 for the public name) or `off` (plain HTTP, for tests behind a terminating proxy).
    pub tls: Tls,
    pub acme_production: bool,
    pub bao_addr: String,
    pub bao_cacert: Option<PathBuf>,
    pub bao_auth_role: String,
    /// A fixed OpenBao token instead of the Kubernetes login, for development.
    pub bao_token: Option<String>,
    pub bao_kv_mount: String,
    pub bao_kv_prefix: String,
    pub kube_api: String,
    pub kube_ca: PathBuf,
    pub sa_token: PathBuf,
    /// Namespace the ServiceAccounts of cluster-wide grants live in.
    pub grant_namespace: String,
    pub entitlements: PathBuf,
    pub push_contact: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tls {
    Acme,
    Off,
}

fn var(name: &str, default: Option<&str>) -> Result<String> {
    match std::env::var(name) {
        Ok(v) if !v.is_empty() => Ok(v),
        _ => default.map(str::to_owned).with_context(|| format!("{name} is not set")),
    }
}

impl Settings {
    pub fn from_env() -> Result<Self> {
        let public_url: url::Url = var("VG_PUBLIC_URL", None)?.parse().context("VG_PUBLIC_URL")?;
        if public_url.host_str().is_none() {
            bail!("VG_PUBLIC_URL needs a host");
        }
        let tls = match var("VG_TLS", Some("acme"))?.as_str() {
            "acme" => Tls::Acme,
            "off" => Tls::Off,
            other => bail!("VG_TLS: {other} is neither acme nor off"),
        };
        Ok(Self {
            public_url,
            listen: var("VG_LISTEN", Some("0.0.0.0:8443"))?,
            tls,
            acme_production: var("VG_ACME_PRODUCTION", Some("true"))? == "true",
            bao_addr: var("VG_BAO_ADDR", None)?,
            bao_cacert: std::env::var("VG_BAO_CACERT")
                .ok()
                .filter(|s| !s.is_empty())
                .map(PathBuf::from),
            bao_auth_role: var("VG_BAO_AUTH_ROLE", Some("vibegrant"))?,
            bao_token: std::env::var("VG_BAO_TOKEN").ok().filter(|s| !s.is_empty()),
            bao_kv_mount: var("VG_BAO_KV_MOUNT", Some("kv"))?,
            bao_kv_prefix: var("VG_BAO_KV_PREFIX", Some("vibegrant"))?,
            kube_api: var("VG_KUBE_API", Some("https://kubernetes.default.svc"))?,
            kube_ca: var(
                "VG_KUBE_CA",
                Some("/var/run/secrets/kubernetes.io/serviceaccount/ca.crt"),
            )?
            .into(),
            sa_token: var(
                "VG_SA_TOKEN",
                Some("/var/run/secrets/kubernetes.io/serviceaccount/token"),
            )?
            .into(),
            grant_namespace: var("VG_GRANT_NAMESPACE", Some("vibegrant"))?,
            entitlements: var("VG_ENTITLEMENTS", Some("/etc/vibegrant/entitlements.toml"))?.into(),
            push_contact: var("VG_PUSH_CONTACT", None)?,
        })
    }

    /// The public URL without a trailing slash.
    pub fn origin(&self) -> String {
        self.public_url.as_str().trim_end_matches('/').to_owned()
    }
}

/// The catalogue: who exists and what can be granted. Kept in a repository, mounted as a file.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalogue {
    #[serde(default)]
    pub persons: BTreeMap<String, Person>,
    #[serde(default)]
    pub entitlements: BTreeMap<String, Entitlement>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    #[serde(default)]
    pub teams: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entitlement {
    pub description: String,
    /// What the ClusterRole allows, in plain words, shown on the approval page.
    pub permissions: String,
    /// The OpenBao Kubernetes role that mints it.
    pub role: String,
    /// ClusterRoleBinding (true) or a RoleBinding in the requested namespace (false).
    #[serde(default)]
    pub cluster_wide: bool,
    /// Namespaces a namespaced grant may be for; `*` allows any.
    #[serde(default)]
    pub namespaces: Vec<String>,
    #[serde(with = "humantime_serde_compat")]
    pub max_ttl: Duration,
    /// Person names or `team:<name>`.
    pub approvers: Vec<String>,
    #[serde(default = "one")]
    pub quorum: usize,
    /// Effects to flag on the approval page: writes, exec, secrets, admin, node.
    #[serde(default)]
    pub marks: Vec<String>,
}

fn one() -> usize {
    1
}

mod humantime_serde_compat {
    use serde::{Deserialize, Deserializer};
    use std::time::Duration;

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Duration, D::Error> {
        let s = String::deserialize(d)?;
        humantime::parse_duration(&s).map_err(serde::de::Error::custom)
    }
}

impl Catalogue {
    pub fn load(path: &std::path::Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        Self::parse(&text)
    }

    pub fn parse(text: &str) -> Result<Self> {
        let c: Catalogue = toml::from_str(text).context("entitlements file")?;
        for (name, e) in &c.entitlements {
            if e.quorum == 0 {
                bail!("entitlement {name}: quorum must be at least 1");
            }
            if !e.cluster_wide && e.namespaces.is_empty() {
                bail!("entitlement {name}: a namespaced entitlement needs namespaces");
            }
            if c.approvers_of(name).len() < e.quorum {
                bail!("entitlement {name}: fewer approvers than its quorum");
            }
        }
        Ok(c)
    }

    /// The persons who may approve (and put on links) an entitlement.
    pub fn approvers_of(&self, entitlement: &str) -> Vec<String> {
        let Some(e) = self.entitlements.get(entitlement) else {
            return vec![];
        };
        let mut out: Vec<String> = self
            .persons
            .iter()
            .filter(|(name, p)| {
                e.approvers.iter().any(|a| match a.strip_prefix("team:") {
                    Some(team) => p.teams.iter().any(|t| t == team),
                    None => a == *name,
                })
            })
            .map(|(name, _)| name.clone())
            .collect();
        out.sort();
        out
    }

    pub fn may_approve(&self, person: &str, entitlement: &str) -> bool {
        self.approvers_of(entitlement).iter().any(|p| p == person)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[persons.alice]
teams = ["owners"]
[persons.bob]

[entitlements.read]
description = "Read the cluster"
permissions = "get, list, watch on everything but Secrets"
role = "vibegrant-read"
cluster_wide = true
max_ttl = "8h"
approvers = ["team:owners"]

[entitlements.operate]
description = "Operate a namespace"
permissions = "read, exec, restart"
role = "vibegrant-operate"
namespaces = ["shop", "blog"]
max_ttl = "2h"
approvers = ["alice", "bob"]
quorum = 2
marks = ["exec", "writes"]
"#;

    #[test]
    fn parses_and_resolves_approvers() {
        let c = Catalogue::parse(SAMPLE).unwrap();
        assert_eq!(c.approvers_of("read"), vec!["alice"]);
        assert_eq!(c.approvers_of("operate"), vec!["alice", "bob"]);
        assert!(c.may_approve("alice", "read"));
        assert!(!c.may_approve("bob", "read"));
        assert_eq!(c.entitlements["read"].max_ttl, Duration::from_secs(8 * 3600));
    }

    #[test]
    fn refuses_unreachable_quorum() {
        let bad = SAMPLE.replace("quorum = 2", "quorum = 3");
        assert!(Catalogue::parse(&bad).is_err());
    }

    #[test]
    fn refuses_namespaced_without_namespaces() {
        let bad = SAMPLE.replace("namespaces = [\"shop\", \"blog\"]\n", "");
        assert!(Catalogue::parse(&bad).is_err());
    }
}
