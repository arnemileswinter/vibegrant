//! Links, requests, approvals, minting and revocation: everything between the HTTP layers and OpenBao.

use std::{collections::HashMap, sync::Arc, time::Duration};

use anyhow::{Context, Result, anyhow, bail};
use tokio::sync::Mutex;
use tracing::warn;
use webauthn_rs::prelude::{Passkey, Uuid, Webauthn, WebauthnBuilder};

use crate::{
    bao::Bao,
    config::{Catalogue, Settings},
    model::*,
    push::{self, Vapid},
    seal,
};

/// What the proxy needs to know about a live grant.
#[derive(Clone, Debug)]
pub struct Live {
    pub request: String,
    pub token_hash: String,
    pub expires: u64,
}

pub struct State {
    pub settings: Settings,
    pub bao: Bao,
    pub catalogue: Catalogue,
    pub webauthn: Webauthn,
    pub vapid: Vapid,
    http: reqwest::Client,
    /// Grant ID -> live grant, for the proxy. Rebuilt from KV at start.
    pub live: Mutex<HashMap<String, Live>>,
    /// Serialises read-modify-write of requests and links.
    write: Mutex<()>,
}

pub type Shared = Arc<State>;

/// One line per event, JSON, for the log store.
macro_rules! event {
    ($kind:expr, $($k:ident = $v:expr),* $(,)?) => {
        tracing::info!(target: "vibegrant::event", event = $kind, $($k = %$v),*)
    };
}
pub(crate) use event;

pub fn person_uuid(name: &str) -> Uuid {
    Uuid::new_v5(&Uuid::NAMESPACE_URL, format!("vibegrant:person:{name}").as_bytes())
}

/// What an agent asks for through a link.
pub struct Ask {
    pub entitlement: String,
    pub namespace: String,
    pub ttl: Duration,
    pub reason: String,
    pub public_key_pem: String,
}

impl State {
    pub async fn new(settings: Settings) -> Result<Shared> {
        let catalogue = Catalogue::load(&settings.entitlements)?;
        let bao = Bao::new(&settings)?;
        let rp_id = settings.public_url.host_str().context("public URL host")?.to_owned();
        let webauthn = WebauthnBuilder::new(&rp_id, &settings.public_url)?
            .rp_name("vibegrant")
            .build()?;
        let vapid = match bao.get::<String>("state/vapid").await? {
            Some(s) => Vapid::from_b64(&s)?,
            None => {
                let v = Vapid::generate();
                bao.put("state/vapid", &v.secret_b64()).await?;
                v
            }
        };
        let s = Arc::new(Self {
            settings,
            bao,
            catalogue,
            webauthn,
            vapid,
            http: reqwest::Client::builder().timeout(Duration::from_secs(15)).build()?,
            live: Mutex::new(HashMap::new()),
            write: Mutex::new(()),
        });
        s.reload_live().await?;
        Ok(s)
    }

    async fn reload_live(&self) -> Result<()> {
        let mut live = HashMap::new();
        for id in self.bao.list("requests").await? {
            if let Some(r) = self.bao.get::<Request>(&format!("requests/{id}")).await?
                && r.status == Status::Approved
                && let (Some(h), Some(exp)) = (r.token_hash.clone(), r.expires)
            {
                live.insert(
                    r.id.clone(),
                    Live {
                        request: r.id,
                        token_hash: h,
                        expires: exp,
                    },
                );
            }
        }
        *self.live.lock().await = live;
        Ok(())
    }

    // ---- persons

    pub async fn person(&self, name: &str) -> Result<PersonState> {
        Ok(self.bao.get(&format!("persons/{name}")).await?.unwrap_or_default())
    }

    pub async fn save_person(&self, name: &str, p: &PersonState) -> Result<()> {
        self.bao.put(&format!("persons/{name}"), p).await
    }

    pub fn known(&self, name: &str) -> bool {
        self.catalogue.persons.contains_key(name)
    }

    /// Takes a one-time enrolment code; true if it matched and was unexpired.
    pub async fn take_enrolment(&self, name: &str, code: &str) -> Result<bool> {
        let key = format!("enrol/{name}");
        let Some(e) = self.bao.get::<Enrolment>(&key).await? else {
            return Ok(false);
        };
        let ok =
            e.expires > now() && openssl::memcmp::eq(e.code.as_bytes(), code.as_bytes()) && e.code.len() == code.len();
        if ok {
            self.bao.delete(&key).await?;
        }
        Ok(ok)
    }

    pub async fn add_passkey(&self, name: &str, pk: Passkey) -> Result<()> {
        let mut p = self.person(name).await?;
        p.passkeys.push(pk);
        self.save_person(name, &p).await?;
        event!("passkey_enrolled", person = name);
        Ok(())
    }

    // ---- links

    /// Creates a link; returns its secret (the only time it exists outside the agent's hands).
    pub async fn create_link(
        &self,
        by: &str,
        entitlements: Vec<String>,
        max_requests: u32,
        valid: Duration,
    ) -> Result<String> {
        if entitlements.is_empty() {
            bail!("a link needs at least one entitlement");
        }
        for e in &entitlements {
            if !self.catalogue.may_approve(by, e) {
                bail!("{by} may not grant {e}");
            }
        }
        if max_requests == 0 || max_requests > 20 {
            bail!("requests per link: 1 to 20");
        }
        if valid > Duration::from_secs(24 * 3600) {
            bail!("a link is valid for at most 24 hours");
        }
        let secret = random_token(32);
        let link = Link {
            id: sha256_hex(secret.as_bytes()),
            created_by: by.to_owned(),
            created: now(),
            expires: now() + valid.as_secs(),
            entitlements,
            max_requests,
            used: 0,
            revoked: false,
        };
        self.bao.put(&format!("links/{}", link.id), &link).await?;
        event!(
            "link_created",
            link = link.id,
            person = by,
            entitlements = link.entitlements.join(","),
            expires = link.expires
        );
        Ok(secret)
    }

    pub async fn link_by_secret(&self, secret: &str) -> Result<Option<Link>> {
        if secret.len() > 100 {
            return Ok(None);
        }
        let l: Option<Link> = self
            .bao
            .get(&format!("links/{}", sha256_hex(secret.as_bytes())))
            .await?;
        Ok(l.filter(|l| l.usable(now())))
    }

    pub async fn links(&self) -> Result<Vec<Link>> {
        let mut out = vec![];
        for id in self.bao.list("links").await? {
            if let Some(l) = self.bao.get::<Link>(&format!("links/{id}")).await? {
                out.push(l);
            }
        }
        out.sort_by_key(|l| std::cmp::Reverse(l.created));
        Ok(out)
    }

    pub async fn revoke_link(&self, id: &str, by: &str) -> Result<()> {
        let _g = self.write.lock().await;
        let key = format!("links/{id}");
        let mut l: Link = self.bao.get(&key).await?.context("no such link")?;
        l.revoked = true;
        self.bao.put(&key, &l).await?;
        event!("link_revoked", link = id, person = by);
        Ok(())
    }

    // ---- requests

    pub fn check_ask(&self, link: &Link, ask: &Ask) -> Result<()> {
        if !link.entitlements.contains(&ask.entitlement) {
            bail!("this link does not offer {}", ask.entitlement);
        }
        let e = self
            .catalogue
            .entitlements
            .get(&ask.entitlement)
            .context("unknown entitlement")?;
        if ask.ttl.is_zero() || ask.ttl > e.max_ttl {
            bail!("ttl must be between 1s and {}", humantime::format_duration(e.max_ttl));
        }
        if e.cluster_wide {
            if !ask.namespace.is_empty() {
                bail!("{} is cluster-wide; leave namespace empty", ask.entitlement);
            }
        } else if ask.namespace.is_empty() || !e.namespaces.iter().any(|n| n == "*" || *n == ask.namespace) {
            bail!("namespace must be one of: {}", e.namespaces.join(", "));
        }
        if ask.reason.trim().is_empty() || ask.reason.len() > 500 {
            bail!("reason: 1 to 500 characters");
        }
        Ok(())
    }

    pub async fn create_request(self: &Shared, link_secret: &str, ask: Ask) -> Result<Request> {
        let key = seal::parse_public_key(&ask.public_key_pem)?;
        let fingerprint = seal::fingerprint(&key)?;
        let _g = self.write.lock().await;
        let mut link = self
            .link_by_secret(link_secret)
            .await?
            .ok_or_else(|| anyhow!("no such link"))?;
        self.check_ask(&link, &ask)?;
        link.used += 1;
        self.bao.put(&format!("links/{}", link.id), &link).await?;
        let id = random_token(12);
        let r = Request {
            id: id.clone(),
            link: link.id.clone(),
            created: now(),
            reason: ask.reason,
            public_key_pem: ask.public_key_pem,
            grant: Grant {
                request: id.clone(),
                entitlement: ask.entitlement,
                namespace: ask.namespace,
                ttl_secs: ask.ttl.as_secs(),
                key_fingerprint: fingerprint,
            },
            status: Status::Pending,
            approvals: vec![],
            denied_by: None,
            lease_id: None,
            service_account: None,
            token_hash: None,
            expires: None,
            sealed: None,
            delivered: false,
        };
        self.bao.put(&format!("requests/{id}"), &r).await?;
        event!(
            "request_created",
            request = id,
            link = link.id,
            entitlement = r.grant.entitlement,
            namespace = r.grant.namespace,
            ttl = r.grant.ttl_secs,
            key = r.grant.key_fingerprint
        );
        let me = self.clone();
        let notify = r.clone();
        tokio::spawn(async move { me.notify(&notify).await });
        Ok(r)
    }

    pub async fn request(&self, id: &str) -> Result<Option<Request>> {
        if id.len() > 64 {
            return Ok(None);
        }
        self.bao.get(&format!("requests/{id}")).await
    }

    pub async fn requests(&self) -> Result<Vec<Request>> {
        let mut out = vec![];
        for id in self.bao.list("requests").await? {
            if let Some(r) = self.bao.get::<Request>(&format!("requests/{id}")).await? {
                out.push(r);
            }
        }
        out.sort_by_key(|r| std::cmp::Reverse(r.created));
        Ok(out)
    }

    /// Hands out the sealed kubeconfig once.
    pub async fn take_sealed(&self, link_secret: &str, id: &str) -> Result<Option<(Request, Option<String>)>> {
        let _g = self.write.lock().await;
        let Some(mut r) = self.request(id).await? else {
            return Ok(None);
        };
        if r.link != sha256_hex(link_secret.as_bytes()) {
            return Ok(None);
        }
        let sealed = r.sealed.take();
        if sealed.is_some() {
            r.delivered = true;
            self.bao.put(&format!("requests/{id}"), &r).await?;
            event!("delivered", request = id);
        }
        Ok(Some((r, sealed)))
    }

    /// The grant an approver would approve, optionally narrowed.
    pub fn narrowed(&self, r: &Request, ttl: Option<Duration>, namespace: Option<String>) -> Result<Grant> {
        let mut g = r.grant.clone();
        if let Some(t) = ttl {
            if t.is_zero() || t.as_secs() > g.ttl_secs {
                bail!("a narrower ttl must be shorter");
            }
            g.ttl_secs = t.as_secs();
        }
        if let Some(ns) = namespace
            && ns != g.namespace
        {
            bail!("the namespace cannot change");
        }
        Ok(g)
    }

    /// Records an approval of exactly `grant` (verified by passkey before this is called); mints at quorum.
    pub async fn approve(&self, id: &str, by: &str, grant: Grant) -> Result<Request> {
        let _g = self.write.lock().await;
        let key = format!("requests/{id}");
        let mut r: Request = self.bao.get(&key).await?.context("no such request")?;
        if r.status != Status::Pending {
            bail!("the request is {:?}", r.status);
        }
        if !self.catalogue.may_approve(by, &r.grant.entitlement) {
            bail!("{by} may not approve {}", r.grant.entitlement);
        }
        if r.approvals.iter().any(|a| a.person == by) {
            bail!("{by} already approved");
        }
        let hash = grant.hash();
        // A narrower approval replaces the grant; earlier approvals of the wider one stay valid for it,
        // since it grants less.
        if grant != r.grant {
            r.grant = grant;
        }
        r.approvals.push(Approval {
            person: by.to_owned(),
            at: now(),
            grant_hash: hash.clone(),
        });
        event!("approved", request = id, person = by, grant = hash);
        let e = self
            .catalogue
            .entitlements
            .get(&r.grant.entitlement)
            .context("entitlement gone")?
            .clone();
        if r.approvals.len() >= e.quorum {
            let ns = if e.cluster_wide {
                self.settings.grant_namespace.clone()
            } else {
                r.grant.namespace.clone()
            };
            let ttl = Duration::from_secs(r.grant.ttl_secs);
            let m = self.bao.mint(&e.role, &ns, e.cluster_wide, ttl).await?;
            let server = format!("{}/k8s/{}", self.settings.origin(), r.id);
            let cluster = self.settings.public_url.host_str().unwrap_or("cluster").to_owned();
            let kc = seal::kubeconfig(&server, &cluster, &r.grant.namespace, &m.token);
            let pubkey = seal::parse_public_key(&r.public_key_pem)?;
            r.sealed = Some(seal::seal(&pubkey, kc.as_bytes())?);
            let th = sha256_hex(m.token.as_bytes());
            let expires = now() + ttl.as_secs();
            r.token_hash = Some(th.clone());
            r.lease_id = Some(m.lease_id.clone());
            r.service_account = Some(m.service_account.clone());
            r.expires = Some(expires);
            r.status = Status::Approved;
            self.live.lock().await.insert(
                r.id.clone(),
                Live {
                    request: r.id.clone(),
                    token_hash: th,
                    expires,
                },
            );
            event!(
                "minted",
                request = id,
                lease = m.lease_id,
                service_account = m.service_account,
                expires = expires
            );
        }
        self.bao.put(&key, &r).await?;
        Ok(r)
    }

    pub async fn deny(&self, id: &str, by: &str) -> Result<()> {
        let _g = self.write.lock().await;
        let key = format!("requests/{id}");
        let mut r: Request = self.bao.get(&key).await?.context("no such request")?;
        if r.status != Status::Pending {
            bail!("the request is {:?}", r.status);
        }
        if !self.catalogue.may_approve(by, &r.grant.entitlement) {
            bail!("{by} may not decide {}", r.grant.entitlement);
        }
        r.status = Status::Denied;
        r.denied_by = Some(by.to_owned());
        self.bao.put(&key, &r).await?;
        event!("denied", request = id, person = by);
        Ok(())
    }

    pub async fn revoke(&self, id: &str, by: &str) -> Result<()> {
        let _g = self.write.lock().await;
        let key = format!("requests/{id}");
        let mut r: Request = self.bao.get(&key).await?.context("no such request")?;
        if r.status != Status::Approved {
            bail!("only an approved grant can be revoked");
        }
        if !self.catalogue.may_approve(by, &r.grant.entitlement) {
            bail!("{by} may not revoke {}", r.grant.entitlement);
        }
        self.live.lock().await.remove(id);
        if let Some(lease) = &r.lease_id {
            self.bao.revoke(lease).await?;
        }
        r.status = Status::Revoked;
        r.sealed = None;
        self.bao.put(&key, &r).await?;
        event!("revoked", request = id, person = by);
        Ok(())
    }

    /// The live grant a proxied call claims, if its token matches.
    pub async fn authorize(&self, grant: &str, token: &str) -> Option<Live> {
        let live = self.live.lock().await;
        let l = live.get(grant)?;
        let ok =
            l.expires > now() && openssl::memcmp::eq(l.token_hash.as_bytes(), sha256_hex(token.as_bytes()).as_bytes());
        ok.then(|| l.clone())
    }

    /// Expires pending requests after an hour, grants at their end, and forgets old records after a week.
    pub async fn sweep(&self) -> Result<()> {
        let t = now();
        self.live.lock().await.retain(|_, l| l.expires > t);
        for r in self.requests().await? {
            let key = format!("requests/{}", r.id);
            let expired_pending = r.status == Status::Pending && r.created + 3600 < t;
            let expired_grant = r.status == Status::Approved && r.expires.is_some_and(|e| e <= t);
            if expired_pending || expired_grant {
                let _g = self.write.lock().await;
                let mut r = r.clone();
                r.status = Status::Expired;
                r.sealed = None;
                self.bao.put(&key, &r).await?;
                event!("expired", request = r.id);
            } else if r.status != Status::Pending && r.status != Status::Approved && r.created + 7 * 86400 < t {
                self.bao.delete(&key).await?;
            }
        }
        for l in self.links().await? {
            if l.expires + 7 * 86400 < t {
                self.bao.delete(&format!("links/{}", l.id)).await?;
            }
        }
        Ok(())
    }

    // ---- notifications

    async fn notify(&self, r: &Request) {
        let body = serde_json::json!({
            "title": format!("An agent asks for {}", r.grant.entitlement),
            "body": format!("{}, {}: {}",
                if r.grant.namespace.is_empty() { "cluster-wide".to_owned() } else { format!("namespace {}", r.grant.namespace) },
                humantime::format_duration(Duration::from_secs(r.grant.ttl_secs)),
                r.reason.chars().take(120).collect::<String>()),
            "request": r.id,
        })
        .to_string();
        for person in self.catalogue.approvers_of(&r.grant.entitlement) {
            let Ok(p) = self.person(&person).await else { continue };
            let mut gone = vec![];
            for sub in &p.push {
                match self.send_push(sub, body.as_bytes()).await {
                    Ok(true) => {}
                    Ok(false) => gone.push(sub.clone()),
                    Err(e) => warn!(person, error = %e, "push failed"),
                }
            }
            if !gone.is_empty() {
                let _g = self.write.lock().await;
                if let Ok(mut p) = self.person(&person).await {
                    p.push.retain(|s| !gone.contains(s));
                    let _ = self.save_person(&person, &p).await;
                }
            }
        }
    }

    /// Ok(false) when the push service says the subscription is gone.
    async fn send_push(&self, sub: &PushSubscription, payload: &[u8]) -> Result<bool> {
        let body = push::encrypt(sub, payload)?;
        let resp = self
            .http
            .post(&sub.endpoint)
            .header("Content-Encoding", "aes128gcm")
            .header("Content-Type", "application/octet-stream")
            .header("TTL", "3600")
            .header("Urgency", "high")
            .header(
                "Authorization",
                self.vapid
                    .authorization(&sub.endpoint, &self.settings.push_contact, now())?,
            )
            .body(body)
            .send()
            .await?;
        match resp.status().as_u16() {
            200..=299 => Ok(true),
            404 | 410 => Ok(false),
            s => Err(anyhow!("push service answered {s}")),
        }
    }
}
