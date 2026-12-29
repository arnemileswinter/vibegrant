use std::{collections::BTreeMap, path::PathBuf, time::Duration};

use anyhow::{Context, Result, bail};
use serde::Deserialize;

/// Process settings, all from the environment.
#[derive(Clone, Debug)]
pub struct Settings {
    /// Public origin, e.g. `https://grant.example.org`; also the passkey relying party.
    pub public_url: url::Url,
    pub listen: String,
    /// A second address for the app (`/app`). When set, the app is served there and not on `listen`, so
    /// it can stay on a private network while links and the proxy are public.
    pub app_listen: Option<String>,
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
    /// Whether vibegrant may make OpenBao's Kubernetes engine read its credential again, by a write to
    /// `kubernetes/config` that names no value, when the cluster refuses the one the engine holds.
    pub bao_engine_reset: bool,
    pub kube_api: String,
    pub kube_ca: PathBuf,
    pub sa_token: PathBuf,
    /// Namespace the ServiceAccounts of cluster-wide grants live in.
    pub grant_namespace: String,
    pub entitlements: PathBuf,
    pub push_contact: String,
    /// Hosts a Web Push endpoint may be on; `*.example.org` covers every name below `example.org`.
    pub push_hosts: Vec<String>,
    /// Calls per minute and source address to the link routes (`/l/...`); 0 turns the limit off.
    pub rate_link: u32,
    /// Starts of a sign-in or an enrolment per minute, source address and person name; a source may start
    /// ten times as many across all names.
    pub rate_signin: u32,
    /// Addresses or CIDRs of proxies in front of vibegrant whose word on the client's address is taken.
    /// Empty: the address of the connection counts and no header is read.
    pub trusted_proxies: Vec<String>,
    /// The header in which those proxies name the client, for example `X-Forwarded-For`.
    pub client_addr_header: Option<String>,
    /// Connections open at once, per listener.
    pub max_connections: usize,
    /// Of those, the connections one source address may hold; 0: no bound of its own.
    pub max_connections_per_source: usize,
    /// An address for metrics and health answers, plain HTTP. Unset: they are served nowhere.
    pub metrics_listen: Option<String>,
}

/// The push services of the current browsers: Chrome and its relatives, Firefox, Safari, Edge.
pub const PUSH_HOSTS: &str =
    "fcm.googleapis.com,jmt17.google.com,updates.push.services.mozilla.com,*.push.apple.com,*.notify.windows.com";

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
        let max_connections: usize = var("VG_MAX_CONNECTIONS", Some("1024"))?
            .parse()
            .context("VG_MAX_CONNECTIONS")?;
        Ok(Self {
            public_url,
            listen: var("VG_LISTEN", Some("0.0.0.0:8443"))?,
            app_listen: std::env::var("VG_APP_LISTEN").ok().filter(|s| !s.is_empty()),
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
            bao_engine_reset: match var("VG_BAO_ENGINE_RESET", Some("false"))?.as_str() {
                "true" => true,
                "false" => false,
                other => bail!("VG_BAO_ENGINE_RESET: {other} is neither true nor false"),
            },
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
            push_hosts: push_hosts(&var("VG_PUSH_HOSTS", Some(PUSH_HOSTS))?)?,
            rate_link: var("VG_RATE_LINK", Some("600"))?.parse().context("VG_RATE_LINK")?,
            rate_signin: var("VG_RATE_SIGNIN", Some("30"))?.parse().context("VG_RATE_SIGNIN")?,
            trusted_proxies: std::env::var("VG_TRUSTED_PROXIES")
                .unwrap_or_default()
                .split(',')
                .map(|p| p.trim().to_owned())
                .filter(|p| !p.is_empty())
                .collect(),
            client_addr_header: std::env::var("VG_CLIENT_ADDR_HEADER").ok().filter(|s| !s.is_empty()),
            max_connections,
            max_connections_per_source: match std::env::var("VG_MAX_CONNECTIONS_PER_SOURCE") {
                Ok(v) if !v.is_empty() => v.parse().context("VG_MAX_CONNECTIONS_PER_SOURCE")?,
                _ => (max_connections / 4).max(1),
            },
            metrics_listen: std::env::var("VG_METRICS_LISTEN").ok().filter(|s| !s.is_empty()),
        })
    }

    /// What a browser sends as `Origin` for the app: scheme, host and port of the public URL.
    pub fn web_origin(&self) -> String {
        self.public_url.origin().ascii_serialization()
    }

    /// The public URL without a trailing slash.
    pub fn origin(&self) -> String {
        self.public_url.as_str().trim_end_matches('/').to_owned()
    }

    /// The path of the public URL with a slash at both ends: `/`, or `/vibegrant/` for
    /// `https://example.org/vibegrant`. Everything vibegrant serves is public below it.
    pub fn root(&self) -> String {
        format!("{}/", self.public_url.path().trim_end_matches('/'))
    }
}

pub fn push_hosts(list: &str) -> Result<Vec<String>> {
    let hosts: Vec<String> = list
        .split(',')
        .map(|h| h.trim().to_ascii_lowercase())
        .filter(|h| !h.is_empty())
        .collect();
    for h in &hosts {
        let name = h.strip_prefix("*.").unwrap_or(h);
        if name.is_empty()
            || !name.contains('.')
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'.')
        {
            bail!("VG_PUSH_HOSTS: {h} is not a host name");
        }
    }
    Ok(hosts)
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
        // A person's name is part of a KV path (`persons/<name>`, `enrol/<name>`), and a role of a mint path.
        for name in c.persons.keys() {
            if !crate::bao::segment_ok(name) {
                bail!(
                    "person {name:?}: a name cannot be empty, `.` or `..`, or contain / \\ ? # % or control characters"
                );
            }
        }
        for (name, e) in &c.entitlements {
            if !crate::bao::segment_ok(&e.role) {
                bail!("entitlement {name}: {:?} is not an OpenBao role name", e.role);
            }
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
pub(crate) mod tests {
    use super::*;

    /// Settings for tests; nothing here is reachable.
    pub(crate) fn settings() -> Settings {
        Settings {
            public_url: "https://grant.example.org".parse().unwrap(),
            listen: "127.0.0.1:0".into(),
            app_listen: None,
            tls: Tls::Off,
            acme_production: false,
            bao_addr: "http://127.0.0.1:1".into(),
            bao_cacert: None,
            bao_auth_role: "vibegrant".into(),
            bao_token: Some("test".into()),
            bao_kv_mount: "kv".into(),
            bao_kv_prefix: "vibegrant".into(),
            bao_engine_reset: false,
            kube_api: "https://kubernetes.invalid".into(),
            kube_ca: "/nonexistent".into(),
            sa_token: "/nonexistent".into(),
            grant_namespace: "vibegrant".into(),
            entitlements: "/nonexistent".into(),
            push_contact: "mailto:ops@example.org".into(),
            push_hosts: push_hosts(PUSH_HOSTS).unwrap(),
            rate_link: 600,
            rate_signin: 30,
            trusted_proxies: vec![],
            client_addr_header: None,
            max_connections: 1024,
            max_connections_per_source: 256,
            metrics_listen: None,
        }
    }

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

    /// F-01: names that become part of an OpenBao path are checked when the catalogue is loaded.
    #[test]
    fn refuses_names_that_could_change_a_storage_path() {
        for bad in ["a/b", "..", "a?b", "a#b", "a%2Fb"] {
            let text = SAMPLE.replace("[persons.bob]", &format!("[persons.bob]\n[persons.\"{bad}\"]"));
            assert!(Catalogue::parse(&text).is_err(), "person {bad:?} was accepted");
        }
        assert!(Catalogue::parse(&SAMPLE.replace("vibegrant-read", "vibegrant-read/../x")).is_err());
        assert!(Catalogue::parse(&SAMPLE.replace("[persons.bob]", "[persons.bob]\n[persons.\"Zoë Ødegård\"]")).is_ok());
    }

    #[test]
    fn the_public_root_is_the_path_of_the_public_url() {
        let at = |url: &str| {
            let mut s = settings();
            s.public_url = url.parse().unwrap();
            (s.root(), s.origin(), s.web_origin())
        };
        let host = "https://grant.example.org".to_owned();
        assert_eq!(
            at("https://grant.example.org"),
            ("/".into(), host.clone(), host.clone())
        );
        assert_eq!(
            at("https://grant.example.org/"),
            ("/".into(), host.clone(), host.clone())
        );
        let under = format!("{host}/vibegrant");
        assert_eq!(
            at("https://grant.example.org/vibegrant"),
            ("/vibegrant/".into(), under.clone(), host.clone())
        );
        assert_eq!(
            at("https://grant.example.org/vibegrant/"),
            ("/vibegrant/".into(), under, host.clone())
        );
        assert_eq!(at("https://grant.example.org/a/b").0, "/a/b/");
    }

    #[test]
    fn push_hosts_are_host_names() {
        assert_eq!(
            push_hosts(" A.example.org, *.b.example ,").unwrap(),
            vec!["a.example.org", "*.b.example"]
        );
        assert!(push_hosts("https://a.example.org").is_err());
        assert!(push_hosts("*").is_err());
        assert!(push_hosts("localhost").is_err());
    }

    #[test]
    fn refuses_namespaced_without_namespaces() {
        let bad = SAMPLE.replace("namespaces = [\"shop\", \"blog\"]\n", "");
        assert!(Catalogue::parse(&bad).is_err());
    }
}
