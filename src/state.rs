//! Links, requests, approvals, minting and revocation: everything between the HTTP layers and OpenBao.

use std::{
    collections::{HashMap, HashSet},
    future::Future,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};

use anyhow::{Context, Result, anyhow, bail};
use sha2::Digest;
use tokio::sync::{Mutex, watch};
use tracing::{error, warn};
use webauthn_rs::{
    fake::{FakePasskeyDistribution, WebauthnFakeCredentialGenerator},
    prelude::{CredentialID, Passkey, Uuid, Webauthn, WebauthnBuilder},
};

use crate::{
    bao::{self, Bao, Conflict, EngineFault, MintFailed, Minted},
    config::{Catalogue, Settings},
    ended::Ended,
    guard::Limits,
    model::*,
    push::{self, Vapid},
    seal,
};

/// A pending request lapses after this long.
pub const PENDING_SECS: u64 = 3600;
/// Kubernetes issues no token for less than ten minutes, and a TTL below one second would be stored as 0.
pub const MIN_TTL: Duration = Duration::from_secs(600);
/// An enrolment code shorter than this (64 bits as hex) is not accepted.
pub const MIN_ENROL_CODE: usize = 16;
/// Push subscriptions per person.
pub const MAX_PUSH: usize = 10;
/// How often a check-and-set write starts over before it gives up.
const CAS_TRIES: usize = 5;
/// Where the leases that no record names are kept until OpenBao has revoked them.
const UNRECORDED_LEASES: &str = "state/leases";
/// The engine is made to read its credential again at most this often. If that did not help a minute ago,
/// it does not help now, and every write to `kubernetes/config` is a write to OpenBao's storage.
const RESET_EVERY: Duration = Duration::from_secs(60);
/// How long a decision waits for the list of unrecorded leases to be stored.
const SAVE_NOW: Duration = Duration::from_secs(5);

/// What the proxy needs to know about a live grant.
#[derive(Clone, Debug)]
pub struct Live {
    pub request: String,
    /// Kept here so that a revocation can be authorised without reading OpenBao.
    pub entitlement: String,
    pub token_hash: String,
    pub expires: u64,
    /// Becomes true when the grant is revoked; streams that are open through the proxy watch it.
    cut: Arc<watch::Sender<bool>>,
}

impl Live {
    fn new(request: String, entitlement: String, token_hash: String, expires: u64) -> Self {
        Self {
            request,
            entitlement,
            token_hash,
            expires,
            cut: Arc::new(watch::channel(false).0),
        }
    }

    /// Completes when the grant ends: it was revoked, or its time is up. A stream that began under the
    /// grant ends with it.
    pub fn ended(&self) -> impl Future<Output = ()> + Send + 'static {
        let mut rx = self.cut.subscribe();
        let left = Duration::from_secs(self.expires.saturating_sub(now()));
        async move {
            let revoked = async {
                // A dropped sender means the grant is no longer tracked at all: that ends the stream too.
                while !*rx.borrow_and_update() && rx.changed().await.is_ok() {}
            };
            tokio::select! {
                _ = revoked => {}
                _ = tokio::time::sleep(left) => {}
            }
        }
    }
}

/// A refusal the caller caused and can correct. Its text is written in this file and is shown to the caller,
/// with `code` for programs. Every other error is internal: it is logged, never sent to a client.
#[derive(Debug)]
pub struct Refusal {
    pub code: &'static str,
    pub text: String,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

impl std::error::Error for Refusal {}

fn refusal(code: &'static str, text: impl Into<String>) -> anyhow::Error {
    Refusal {
        code,
        text: text.into(),
    }
    .into()
}

fn invalid(text: impl Into<String>) -> anyhow::Error {
    refusal("invalid_input", text)
}

fn forbidden(text: impl Into<String>) -> anyhow::Error {
    refusal("forbidden", text)
}

fn not_found(text: impl Into<String>) -> anyhow::Error {
    refusal("not_found", text)
}

fn conflict(text: impl Into<String>) -> anyhow::Error {
    refusal("conflict", text)
}

/// The proxy no longer serves the grant, but OpenBao has not confirmed the end of its lease yet (or could not
/// even be told). vibegrant keeps trying until it has.
#[derive(Debug)]
pub struct RevocationPending;

impl std::fmt::Display for RevocationPending {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the grant is cut off at the proxy; revoking its lease in OpenBao is still pending")
    }
}

impl std::error::Error for RevocationPending {}

const CHANGED: &str = "the request changed since you looked at it; check it and approve again";

pub struct State {
    pub settings: Settings,
    pub bao: Bao,
    pub catalogue: Catalogue,
    pub webauthn: Webauthn,
    pub vapid: Vapid,
    /// Credential IDs for names that cannot sign in, so that the first sign-in step answers alike for all.
    decoys: WebauthnFakeCredentialGenerator<FakePasskeyDistribution>,
    http: reqwest::Client,
    /// Grant ID -> live grant, for the proxy. Rebuilt from KV at start.
    pub live: Mutex<HashMap<String, Live>>,
    /// Grants that left `live` a short while ago, for the proxy's answer to their tokens.
    pub ended: Ended,
    /// One decision at a time (approve, deny, revoke, close a link, the sweep), so that two approvals do not
    /// both mint. It is taken only by signed-in approvers and the sweep, never on a path that needs no
    /// sign-in. Every write is check-and-set as well, so a writer outside this process is noticed too.
    decide: Mutex<()>,
    /// Revocations that are in force at the proxy but could not be written to KV yet: request -> person.
    unrecorded: Mutex<HashMap<String, String>>,
    /// Leases that no record names and that OpenBao could not revoke yet: minted for a grant that could not
    /// be recorded. Kept in KV as well (`UNRECORDED_LEASES`), so that a restart does not forget them.
    orphans: Mutex<Vec<String>>,
    /// `orphans` changed and KV does not have the change yet.
    orphans_unsaved: AtomicBool,
    /// What the records said when they were last read: revocations that are recorded and not complete, and
    /// ended grants whose lease OpenBao has not confirmed gone. For the metrics.
    left: std::sync::Mutex<(usize, usize)>,
    /// Sweeps so far; each begins with another of the leases that are left.
    round: AtomicUsize,
    /// When the engine was last made to read its credential again.
    last_reset: std::sync::Mutex<Option<Instant>>,
    /// Whether the cluster refused the credential of OpenBao's Kubernetes engine when it was last used. In
    /// memory, of this instance.
    engine: std::sync::Mutex<Engine>,
    /// Rate limits for the routes that need no sign-in.
    pub limits: Limits,
}

pub type Shared = Arc<State>;

#[derive(Default)]
struct Engine {
    /// When its credential was first and last refused, with no success since.
    refused: Option<(u64, u64)>,
    /// Leases it could not revoke for that reason. When one of them is revoked after all, it works again.
    stuck: HashSet<String>,
}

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

/// A Kubernetes namespace name: a DNS label.
fn dns_label(s: &str) -> bool {
    let b = s.as_bytes();
    (1..=63).contains(&b.len())
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
        && b[0] != b'-'
        && b[b.len() - 1] != b'-'
}

/// Characters that do not show, or that change how the text around them shows, have no place in a reason
/// that a person reads before approving.
fn plain_text(s: &str) -> bool {
    !s.chars().any(|c| {
        c.is_control()
            || matches!(c,
                '\u{ad}' | '\u{61c}' | '\u{115f}' | '\u{1160}' | '\u{180e}' | '\u{3164}' | '\u{ffa0}'
                | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}'
                | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e007f}')
    })
}

/// The start of an agent's reason as a notification quotes it. A quotation mark inside it would end the
/// quotation early, and what follows would read as vibegrant's own words.
fn said(reason: &str) -> String {
    reason
        .chars()
        .take(120)
        .map(|c| match c {
            '"'
            | '\u{ab}'
            | '\u{bb}'
            | '\u{201c}'..='\u{201f}'
            | '\u{2033}'
            | '\u{2036}'
            | '\u{301d}'..='\u{301f}'
            | '\u{ff02}' => '\'',
            c => c,
        })
        .collect()
}

fn enrolment_matches(e: &Enrolment, code: &str) -> bool {
    // The length first: `memcmp::eq` panics on unequal lengths.
    e.expires > now()
        && e.code.len() >= MIN_ENROL_CODE
        && e.code.len() == code.len()
        && openssl::memcmp::eq(e.code.as_bytes(), code.as_bytes())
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
        // The decoy key must be secret and the same after a restart; it is derived from the VAPID key,
        // which is both.
        let decoy_key = sha2::Sha256::digest(format!("vibegrant decoy credentials:{}", vapid.secret_b64()));
        let decoys = WebauthnFakeCredentialGenerator::new(&decoy_key).map_err(|e| anyhow!("decoy generator: {e}"))?;
        seal::signer()?;
        let orphans: Vec<String> = bao.get(UNRECORDED_LEASES).await?.unwrap_or_default();
        let s = Arc::new(Self {
            http: push::client()?,
            limits: Limits::new(settings.rate_link, settings.rate_signin),
            settings,
            bao,
            catalogue,
            webauthn,
            vapid,
            decoys,
            live: Mutex::new(HashMap::new()),
            ended: Ended::default(),
            decide: Mutex::new(()),
            unrecorded: Mutex::new(HashMap::new()),
            orphans: Mutex::new(orphans),
            orphans_unsaved: AtomicBool::new(false),
            left: Default::default(),
            round: AtomicUsize::new(0),
            last_reset: Default::default(),
            engine: Default::default(),
        });
        s.reload_live().await?;
        Ok(s)
    }

    /// Loads the grants the proxy serves: approved ones only. A grant whose revocation was asked for
    /// (`revoking`, or still waiting in memory to be recorded) is never admitted again.
    pub(crate) async fn reload_live(&self) -> Result<()> {
        let mut live = HashMap::new();
        // A copy: no lock is held while OpenBao is read.
        let unrecorded: HashSet<String> = self.unrecorded.lock().await.keys().cloned().collect();
        let mut left = (0, 0);
        for r in self.requests().await? {
            left.0 += usize::from(r.status == Status::Revoking && !unrecorded.contains(&r.id));
            left.1 += usize::from(r.lease_left());
            let ended = match r.status {
                Status::Revoking | Status::Revoked => r.revoked_at,
                Status::Expired => r.expires,
                _ => None,
            };
            if let (Some(h), Some(at)) = (&r.token_hash, ended) {
                self.ended.note(&r.id, h, at);
            }
            if r.status == Status::Approved
                && !unrecorded.contains(&r.id)
                && let (Some(h), Some(exp)) = (r.token_hash.clone(), r.expires)
            {
                live.insert(r.id.clone(), Live::new(r.id, r.grant.entitlement, h, exp));
            }
        }
        self.ended.forget_before(now());
        *self.live.lock().await = live;
        *self.left.lock().expect("counts") = left;
        Ok(())
    }

    /// Takes a grant away from the proxy and ends the streams open under it. No storage, no waiting.
    async fn cut(&self, id: &str) -> bool {
        match self.live.lock().await.remove(id) {
            Some(l) => {
                l.cut.send_replace(true);
                self.ended.note(id, &l.token_hash, now());
                true
            }
            None => false,
        }
    }

    // ---- OpenBao's Kubernetes engine

    /// When the engine's credential was first and last refused (Unix time), if nothing has worked since.
    /// It says what was seen, not what is: nothing asks the engine in between.
    pub fn engine_refused(&self) -> Option<(u64, u64)> {
        self.engine.lock().expect("engine state").refused
    }

    /// What is waiting to be finished, for the metrics: revocations that OpenBao has not completed
    /// (recorded or, while storage is down, only in force at the proxy), and leases of no live grant that
    /// OpenBao has not revoked yet. Both come from storage, so a restart does not set them to zero.
    pub async fn waiting(&self) -> (usize, usize) {
        let (revoking, leases) = *self.left.lock().expect("counts");
        (
            self.unrecorded.lock().await.len() + revoking,
            self.orphans.lock().await.len() + leases,
        )
    }

    /// Writes the list of leases that no record names to KV, without those in `gone`, which OpenBao has
    /// revoked. What another instance has listed there meanwhile is taken over. If the write fails, the
    /// sweep writes it later.
    async fn save_orphans(&self, gone: &[String]) {
        self.orphans.lock().await.retain(|l| !gone.contains(l));
        let saved = async {
            for _ in 0..CAS_TRIES {
                let (stored, version) = self
                    .bao
                    .get_versioned::<Vec<String>>(UNRECORDED_LEASES)
                    .await?
                    .unwrap_or_default();
                let list = {
                    let mut held = self.orphans.lock().await;
                    for lease in stored {
                        if !gone.contains(&lease) && !held.contains(&lease) {
                            held.push(lease);
                        }
                    }
                    held.clone()
                };
                match self.bao.put_cas(UNRECORDED_LEASES, &list, version).await {
                    Ok(_) => return Ok(()),
                    Err(e) if e.is::<Conflict>() => continue,
                    Err(e) => return Err(e),
                }
            }
            bail!("the list of unrecorded leases kept changing")
        }
        .await;
        self.orphans_unsaved.store(saved.is_err(), Ordering::Relaxed);
        if let Err(e) = saved {
            warn!(error = %format!("{e:#}"), "the list of unrecorded leases is not stored yet");
        }
    }

    fn engine_failed(&self, fault: EngineFault, lease: Option<&str>) {
        if !fault.stands() {
            return;
        }
        let mut e = self.engine.lock().expect("engine state");
        let t = now();
        e.refused = Some((e.refused.map_or(t, |(first, _)| first), t));
        e.stuck.extend(lease.map(str::to_owned));
    }

    /// As if the last reset of the engine had been more than `RESET_EVERY` ago.
    #[cfg(test)]
    pub(crate) fn a_minute_passes_for_the_engine(&self) {
        *self.last_reset.lock().expect("reset time") = None;
    }

    fn engine_worked(&self) {
        *self.engine.lock().expect("engine state") = Engine::default();
    }

    /// After the cluster refused the engine's credential: has the engine read it again, if the setting
    /// allows that. `true`: the same call is worth one more try.
    async fn engine_reset(&self, after: &str) -> bool {
        if !self.settings.bao_engine_reset {
            return false;
        }
        {
            let mut last = self.last_reset.lock().expect("reset time");
            if last.is_some_and(|at| at.elapsed() < RESET_EVERY) {
                return false;
            }
            *last = Some(Instant::now());
        }
        match self.bao.reset_engine().await {
            Ok(()) => {
                event!("engine_reset", after = after);
                true
            }
            Err(e) => {
                // Not a reset: the next call may try.
                *self.last_reset.lock().expect("reset time") = None;
                warn!(error = %format!("{e:#}"), "VG_BAO_ENGINE_RESET is set, but OpenBao did not take the write to kubernetes/config");
                false
            }
        }
    }

    /// Mints, and once more if the engine's credential was refused and the engine could be reset.
    async fn mint(&self, role: &str, namespace: &str, cluster_wide: bool, ttl: Duration) -> Result<Minted> {
        let first = self.bao.mint(role, namespace, cluster_wide, ttl).await;
        let refused = |e: &anyhow::Error| e.downcast_ref::<MintFailed>().is_some_and(|f| f.fault.stands());
        match first {
            Err(e) if refused(&e) && self.engine_reset("mint").await => {
                self.bao.mint(role, namespace, cluster_wide, ttl).await
            }
            other => other,
        }
    }

    /// Revokes a lease, and notes what the answer says about the engine.
    async fn revoke_lease(&self, lease: &str) -> Result<()> {
        let mut answer = self.bao.revoke(lease).await;
        if let Err(e) = &answer
            && bao::revoke_fault(e).is_some_and(EngineFault::stands)
            && self.engine_reset("revoke").await
        {
            answer = self.bao.revoke(lease).await;
        }
        match answer {
            Ok(()) => {
                // An answer for a lease that is already gone says nothing about the engine.
                if self.engine.lock().expect("engine state").stuck.contains(lease) {
                    self.engine_worked();
                }
                Ok(())
            }
            Err(e) => {
                if let Some(fault) = bao::revoke_fault(&e) {
                    self.engine_failed(fault, Some(lease));
                }
                Err(e)
            }
        }
    }

    // ---- persons

    pub fn known(&self, name: &str) -> bool {
        self.catalogue.persons.contains_key(name)
    }

    /// The KV key of a person's entry. Only names from the catalogue ever become part of a storage path.
    fn person_key(&self, dir: &str, name: &str) -> Result<String> {
        if !self.known(name) {
            // The name is not repeated: it is whatever a caller typed, and this text goes to the log.
            bail!("a name that is not in the catalogue was about to be used as a storage key");
        }
        Ok(format!("{dir}/{name}"))
    }

    pub async fn person(&self, name: &str) -> Result<PersonState> {
        Ok(self
            .bao
            .get(&self.person_key("persons", name)?)
            .await?
            .unwrap_or_default())
    }

    /// Reads a person's record, changes it and writes it back with check-and-set. When someone else wrote
    /// in between (another sign-in, an administrator removing a passkey), it starts over from the new
    /// record instead of overwriting it.
    pub async fn update_person<R>(
        &self,
        name: &str,
        mut change: impl FnMut(&mut PersonState) -> Result<R>,
    ) -> Result<R> {
        let key = self.person_key("persons", name)?;
        for _ in 0..CAS_TRIES {
            let (mut p, version) = self.bao.get_versioned::<PersonState>(&key).await?.unwrap_or_default();
            let out = change(&mut p)?;
            match self.bao.put_cas(&key, &p, version).await {
                Ok(_) => return Ok(out),
                Err(e) if e.is::<Conflict>() => continue,
                Err(e) => return Err(e),
            }
        }
        bail!("the record of {name} kept changing");
    }

    /// Credential IDs to show for a name that has no passkey here, so that it looks like one that has.
    /// The same name always gets the same IDs.
    pub fn decoy_credentials(&self, name: &str) -> Vec<CredentialID> {
        // The generator sometimes gives none, which no enrolled person has; then the next variant is taken.
        (0u8..8)
            .filter_map(|i| self.decoys.generate(&[name.as_bytes(), &[0, i]].concat()).ok())
            .find(|ids| !ids.is_empty())
            .unwrap_or_default()
    }

    /// Whether `code` is the person's unexpired, unused enrolment code. Nothing is spent here; the code is
    /// spent by `claim_enrolment` once a passkey has been made with it.
    pub async fn take_enrolment(&self, name: &str, code: &str) -> Result<bool> {
        let key = self.person_key("enrol", name)?;
        let Some(e) = self.bao.get::<Enrolment>(&key).await? else {
            return Ok(false);
        };
        if e.code.len() < MIN_ENROL_CODE {
            warn!(
                person = name,
                "the enrolment code is shorter than {MIN_ENROL_CODE} characters and is not accepted"
            );
        }
        Ok(enrolment_matches(&e, code))
    }

    /// Spends the code: its entry is marked as lapsed, with check-and-set, so of several callers with the
    /// same code exactly one succeeds. Returns the entry as it was, for `end_enrolment`.
    pub async fn claim_enrolment(&self, name: &str, code: &str) -> Result<Option<Enrolment>> {
        let key = self.person_key("enrol", name)?;
        let Some((e, version)) = self.bao.get_versioned::<Enrolment>(&key).await? else {
            return Ok(None);
        };
        if !enrolment_matches(&e, code) {
            return Ok(None);
        }
        let spent = Enrolment {
            expires: 0,
            ..e.clone()
        };
        match self.bao.put_cas(&key, &spent, version).await {
            Ok(_) => Ok(Some(e)),
            Err(e) if e.is::<Conflict>() => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// After `claim_enrolment`: forgets the code when the passkey was stored (`unused` is `None`), or puts
    /// it back when it was not, so that a storage fault does not cost the person their code.
    pub async fn end_enrolment(&self, name: &str, unused: Option<Enrolment>) {
        let Ok(key) = self.person_key("enrol", name) else {
            return;
        };
        let done = match unused {
            None => self.bao.delete(&key).await,
            Some(e) => match self.bao.get_versioned::<Enrolment>(&key).await {
                Ok(Some((_, version))) => self.bao.put_cas(&key, &e, version).await.map(|_| ()),
                Ok(None) => Ok(()),
                Err(e) => Err(e),
            },
        };
        if let Err(e) = done {
            // Either way the entry stays marked as lapsed, so the code cannot be used again.
            warn!(person = name, error = %e, "the enrolment code could not be cleared");
        }
    }

    pub async fn add_passkey(&self, name: &str, pk: Passkey) -> Result<()> {
        self.update_person(name, |p| {
            if !p.passkeys.contains(&pk) {
                p.passkeys.push(pk.clone());
            }
            Ok(())
        })
        .await?;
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
            return Err(invalid("a link needs at least one entitlement"));
        }
        for e in &entitlements {
            if !self.catalogue.may_approve(by, e) {
                return Err(forbidden(format!("{by} may not grant {e}")));
            }
        }
        if max_requests == 0 || max_requests > 20 {
            return Err(invalid("requests per link: 1 to 20"));
        }
        if valid > Duration::from_secs(24 * 3600) {
            return Err(invalid("a link is valid for at most 24 hours"));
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
            revoked_by: None,
            revoked_at: None,
        };
        self.bao.put_cas(&format!("links/{}", link.id), &link, 0).await?;
        event!(
            "link_created",
            link = link.id,
            person = by,
            entitlements = link.entitlements.join(","),
            expires = link.expires
        );
        Ok(secret)
    }

    async fn load_link(&self, id: &LinkId) -> Result<Option<(Link, u64)>> {
        let found = self.bao.get_versioned::<Link>(&format!("links/{id}")).await?;
        if let Some((l, _)) = &found
            && l.id != id.as_str()
        {
            bail!("KV entry links/{id} holds another link");
        }
        Ok(found)
    }

    pub async fn link_by_secret(&self, secret: &str) -> Result<Option<Link>> {
        // Anything that is not shaped like a secret is no link, and is not worth asking OpenBao about.
        let Some(secret) = LinkSecret::parse(secret) else {
            return Ok(None);
        };
        Ok(self
            .load_link(&secret.id())
            .await?
            .map(|(l, _)| l)
            .filter(|l| l.usable(now())))
    }

    pub async fn links(&self) -> Result<Vec<Link>> {
        let mut out = vec![];
        for id in self.bao.list("links").await? {
            if let Some(id) = LinkId::parse(&id)
                && let Some((l, _)) = self.load_link(&id).await?
            {
                out.push(l);
            }
        }
        out.sort_by_key(|l| std::cmp::Reverse(l.created));
        Ok(out)
    }

    /// Closes a link: no new requests through it, and the pending ones are refused.
    pub async fn revoke_link(&self, id: &str, by: &str) -> Result<()> {
        let Some(id) = LinkId::parse(id) else {
            return Err(not_found("no such link"));
        };
        let _g = self.decide.lock().await;
        let mut tries = 0;
        loop {
            let (mut l, version) = self.load_link(&id).await?.ok_or_else(|| not_found("no such link"))?;
            // As for creating and listing: the link's creator, or someone who may grant what it offers.
            if l.created_by != by && !l.entitlements.iter().any(|e| self.catalogue.may_approve(by, e)) {
                return Err(forbidden(format!("{by} may not close this link")));
            }
            if l.revoked {
                break;
            }
            l.revoked = true;
            l.revoked_by = Some(by.to_owned());
            l.revoked_at = Some(now());
            // An agent's request may count a use of the link at the same moment; then start over.
            match self.bao.put_cas(&format!("links/{id}"), &l, version).await {
                Ok(_) => {
                    event!("link_revoked", link = id, person = by);
                    break;
                }
                Err(e) if e.is::<Conflict>() && tries < CAS_TRIES => tries += 1,
                Err(e) => return Err(e),
            }
        }
        for r in self.requests().await? {
            if r.status == Status::Pending
                && r.link == id.as_str()
                && let Some(rid) = RequestId::parse(&r.id)
            {
                self.deny_for_closed_link(&rid, Some(by)).await?;
            }
        }
        Ok(())
    }

    /// Ends a pending request because its link was closed. The caller holds `decide`.
    async fn deny_for_closed_link(&self, id: &RequestId, by: Option<&str>) -> Result<()> {
        let Some((mut r, version)) = self.load(id).await? else {
            return Ok(());
        };
        if r.status != Status::Pending {
            return Ok(());
        }
        r.status = Status::Denied;
        r.denied_by = by.map(str::to_owned);
        r.denied_reason = Some("link_revoked".into());
        r.denied_at = Some(now());
        match self.store(&r, version).await {
            Ok(_) => {
                event!(
                    "denied",
                    request = id,
                    person = by.unwrap_or(""),
                    reason = "link_revoked"
                );
                Ok(())
            }
            // It changed under us; `approve` checks the link itself, and the sweep comes back to it.
            Err(e) if e.is::<Conflict>() => Ok(()),
            Err(e) => Err(e),
        }
    }

    // ---- requests

    pub fn check_ask(&self, link: &Link, ask: &Ask) -> Result<()> {
        if !link.entitlements.contains(&ask.entitlement) {
            return Err(invalid("this link does not offer that entitlement"));
        }
        let e = self
            .catalogue
            .entitlements
            .get(&ask.entitlement)
            .ok_or_else(|| invalid("unknown entitlement"))?;
        if ask.ttl.subsec_nanos() != 0 || ask.ttl < MIN_TTL || ask.ttl > e.max_ttl {
            return Err(invalid(format!(
                "ttl must be whole seconds between {} and {}",
                humantime::format_duration(MIN_TTL),
                humantime::format_duration(e.max_ttl)
            )));
        }
        if e.cluster_wide {
            if !ask.namespace.is_empty() {
                return Err(invalid(format!(
                    "{} is cluster-wide; leave namespace empty",
                    ask.entitlement
                )));
            }
        } else if !dns_label(&ask.namespace) || !e.namespaces.iter().any(|n| n == "*" || *n == ask.namespace) {
            return Err(invalid(format!(
                "namespace must be one of: {}",
                e.namespaces.join(", ")
            )));
        }
        if ask.reason.trim().is_empty() || ask.reason.len() > 500 || !plain_text(&ask.reason) {
            return Err(invalid(
                "reason: 1 to 500 characters of plain text on one line (no control or invisible characters)",
            ));
        }
        Ok(())
    }

    pub async fn create_request(self: &Shared, link_secret: &str, ask: Ask) -> Result<Request> {
        let Some(secret) = LinkSecret::parse(link_secret) else {
            return Err(not_found("no such link"));
        };
        // These texts come from `seal` and name only what is wrong with the key that was sent.
        let key = seal::parse_public_key(&ask.public_key_pem).map_err(|e| invalid(e.to_string()))?;
        let fingerprint = seal::fingerprint(&key)?;
        let public_key_pem = seal::public_key_pem(&key)?;
        let link_id = secret.id();
        // Counting the use is check-and-set, not under a lock: of two requests for the last use one loses
        // and finds the link used up, and nobody without a link can hold anything up.
        let mut tries = 0;
        let link = loop {
            let (mut link, version) = self
                .load_link(&link_id)
                .await?
                .filter(|(l, _)| l.usable(now()))
                .ok_or_else(|| not_found("no such link"))?;
            self.check_ask(&link, &ask)?;
            link.used += 1;
            match self.bao.put_cas(&format!("links/{link_id}"), &link, version).await {
                Ok(_) => break link,
                Err(e) if e.is::<Conflict>() && tries < CAS_TRIES => tries += 1,
                Err(e) => return Err(e),
            }
        };
        let id = random_token(12);
        let r = Request {
            id: id.clone(),
            link: link.id.clone(),
            created: now(),
            reason: ask.reason,
            public_key_pem,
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
            denied_reason: None,
            denied_at: None,
            revoked_by: None,
            revoked_at: None,
            lease_id: None,
            lease_ended: None,
            service_account: None,
            token_hash: None,
            expires: None,
            sealed: None,
            delivered: false,
            asked_ttl_secs: Some(ask.ttl.as_secs()),
        };
        self.bao.put_cas(&format!("requests/{id}"), &r, 0).await?;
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

    /// The record of one request and its KV version. The record must be the one that was asked for.
    async fn load(&self, id: &RequestId) -> Result<Option<(Request, u64)>> {
        let found = self.bao.get_versioned::<Request>(&format!("requests/{id}")).await?;
        if let Some((r, _)) = &found
            && r.id != id.as_str()
        {
            bail!("KV entry requests/{id} holds another request");
        }
        Ok(found)
    }

    /// Writes a record that was read at `version`; fails with `Conflict` if it changed since.
    async fn store(&self, r: &Request, version: u64) -> Result<u64> {
        let id = RequestId::parse(&r.id).context("a request with an unusable ID")?;
        self.bao.put_cas(&format!("requests/{id}"), r, version).await
    }

    pub async fn request(&self, id: &str) -> Result<Option<Request>> {
        let Some(id) = RequestId::parse(id) else {
            return Ok(None);
        };
        Ok(self.load(&id).await?.map(|(r, _)| r))
    }

    pub async fn requests(&self) -> Result<Vec<Request>> {
        let mut out = vec![];
        for id in self.bao.list("requests").await? {
            if let Some(id) = RequestId::parse(&id)
                && let Some((r, _)) = self.load(&id).await?
            {
                out.push(r);
            }
        }
        out.sort_by_key(|r| std::cmp::Reverse(r.created));
        Ok(out)
    }

    /// Hands out the sealed kubeconfig once. Reached without sign-in: the secret and the ID are checked for
    /// their shape before OpenBao is asked, and no lock is held; of two polls at once, check-and-set lets one
    /// deliver.
    pub async fn take_sealed(&self, link_secret: &str, id: &str) -> Result<Option<(Request, Option<String>)>> {
        let (Some(secret), Some(id)) = (LinkSecret::parse(link_secret), RequestId::parse(id)) else {
            return Ok(None);
        };
        let link = secret.id();
        for _ in 0..CAS_TRIES {
            let Some((mut r, version)) = self.load(&id).await? else {
                return Ok(None);
            };
            if r.link != link.as_str() {
                return Ok(None);
            }
            let sealed = if r.status == Status::Approved {
                r.sealed.take()
            } else {
                None
            };
            let Some(sealed) = sealed else {
                return Ok(Some((r, None)));
            };
            r.delivered = true;
            match self.store(&r, version).await {
                Ok(_) => {
                    event!("delivered", request = id);
                    return Ok(Some((r, Some(sealed))));
                }
                Err(e) if e.is::<Conflict>() => continue,
                Err(e) => return Err(e),
            }
        }
        bail!("request {id} kept changing");
    }

    /// The grant an approver would approve, optionally narrowed.
    pub fn narrowed(&self, r: &Request, ttl: Option<Duration>, namespace: Option<String>) -> Result<Grant> {
        let mut g = r.grant.clone();
        if let Some(t) = ttl {
            if t.as_secs() > g.ttl_secs {
                return Err(invalid("a narrower ttl must be shorter"));
            }
            if t.subsec_nanos() != 0 || t < MIN_TTL.min(Duration::from_secs(g.ttl_secs)) {
                return Err(invalid(format!(
                    "a narrower ttl must be whole seconds and at least {}",
                    humantime::format_duration(MIN_TTL)
                )));
            }
            g.ttl_secs = t.as_secs();
        }
        if let Some(ns) = namespace
            && ns != g.namespace
        {
            return Err(invalid("the namespace cannot change"));
        }
        Ok(g)
    }

    #[cfg(test)]
    pub async fn approve(&self, id: &str, by: &str, grant: Grant) -> Result<Request> {
        self.approve_with(id, by, grant, None).await
    }

    /// Records an approval of `grant` (verified by passkey before this is called, with `evidence` of it);
    /// mints at quorum. `grant` must be the stored grant or a narrower one: an approval counts for the grant
    /// it was given for and for any narrower one, never for a wider one.
    pub async fn approve_with(&self, id: &str, by: &str, grant: Grant, evidence: Option<Evidence>) -> Result<Request> {
        let Some(id) = RequestId::parse(id) else {
            return Err(not_found("no such request"));
        };
        let _g = self.decide.lock().await;
        let (mut r, version) = self.load(&id).await?.ok_or_else(|| not_found("no such request"))?;
        if r.status != Status::Pending {
            return Err(conflict(format!("the request is {:?}", r.status)));
        }
        if r.created + PENDING_SECS < now() {
            return Err(conflict("the request is Expired"));
        }
        if !self.catalogue.may_approve(by, &r.grant.entitlement) {
            return Err(forbidden(format!("{by} may not approve {}", r.grant.entitlement)));
        }
        if r.approvals.iter().any(|a| a.person == by) {
            return Err(conflict(format!("{by} already approved")));
        }
        // A closed link refuses its pending requests; this one may have been made just as it was closed.
        let link = LinkId::parse(&r.link).context("a request with an unusable link ID")?;
        if !self.load_link(&link).await?.is_some_and(|(l, _)| !l.revoked) {
            return Err(conflict("the request is Denied: its link was closed"));
        }
        // The grant of this ceremony was computed when the passkey step began. Since then another approver
        // may have narrowed the request; their approval must not end up counted for more than they saw.
        let cur = &r.grant;
        if grant.request != cur.request
            || grant.entitlement != cur.entitlement
            || grant.namespace != cur.namespace
            || grant.key_fingerprint != cur.key_fingerprint
            || grant.ttl_secs == 0
        {
            return Err(conflict(CHANGED));
        }
        if grant.ttl_secs > cur.ttl_secs {
            return Err(conflict(format!("a narrower ttl must be shorter: {CHANGED}")));
        }
        let hash = grant.hash();
        // A narrower approval replaces the grant; earlier approvals of the wider one stay valid for it,
        // since it grants less.
        r.grant = grant;
        r.approvals.push(Approval {
            person: by.to_owned(),
            at: now(),
            grant_hash: hash.clone(),
            evidence,
        });
        let e = self
            .catalogue
            .entitlements
            .get(&r.grant.entitlement)
            .context("entitlement gone")?
            .clone();
        let mut minted: Option<(Minted, Live)> = None;
        if r.approvals.len() >= e.quorum {
            // Everything that can fail without OpenBao comes before the mint.
            let pubkey = seal::parse_public_key(&r.public_key_pem)?;
            if seal::fingerprint(&pubkey)? != r.grant.key_fingerprint {
                bail!("request {id}: the stored key is not the one whose fingerprint was approved");
            }
            let ns = if e.cluster_wide {
                self.settings.grant_namespace.clone()
            } else {
                r.grant.namespace.clone()
            };
            let ttl = Duration::from_secs(r.grant.ttl_secs);
            let m = match self.mint(&e.role, &ns, e.cluster_wide, ttl).await {
                Ok(m) => m,
                Err(err) => {
                    if let Some(f) = err.downcast_ref::<MintFailed>() {
                        self.engine_failed(f.fault, None);
                        event!(
                            "mint_failed",
                            request = id,
                            person = by,
                            entitlement = r.grant.entitlement,
                            role = e.role,
                            fault = f.fault
                        );
                    }
                    return Err(err);
                }
            };
            self.engine_worked();
            // From here on a lease exists. It ends up in the stored record, or it is revoked.
            let server = format!("{}/k8s/{}", self.settings.origin(), r.id);
            let cluster = self.settings.public_url.host_str().unwrap_or("cluster").to_owned();
            let kc = seal::kubeconfig(&server, &cluster, &r.grant.namespace, &m.token);
            match seal::seal(&pubkey, kc.as_bytes()) {
                Ok(sealed) => r.sealed = Some(sealed),
                Err(e) => {
                    self.drop_lease(&m.lease_id).await;
                    return Err(e);
                }
            }
            let th = sha256_hex(m.token.as_bytes());
            // The grant ends when OpenBao's lease ends, if that is sooner than what was approved.
            let expires = now() + m.lease_secs.map_or(ttl.as_secs(), |l| l.min(ttl.as_secs()));
            r.token_hash = Some(th.clone());
            r.lease_id = Some(m.lease_id.clone());
            r.service_account = Some(m.service_account.clone());
            r.expires = Some(expires);
            r.status = Status::Approved;
            let live = Live::new(r.id.clone(), r.grant.entitlement.clone(), th, expires);
            minted = Some((m, live));
        }
        if let Err(e) = self.store(&r, version).await {
            if let Some((m, _)) = &minted {
                self.drop_lease(&m.lease_id).await;
            }
            return Err(if e.is::<Conflict>() { conflict(CHANGED) } else { e });
        }
        // The record is stored: only now do the events exist and does the proxy accept the token.
        event!("approved", request = id, person = by, grant = hash);
        if let Some((m, live)) = minted {
            event!(
                "minted",
                request = id,
                lease = m.lease_id,
                service_account = m.service_account,
                expires = live.expires
            );
            self.live.lock().await.insert(r.id.clone(), live);
        }
        Ok(r)
    }

    /// Revokes a lease that no record names. If OpenBao refuses now, the sweep tries again.
    async fn drop_lease(&self, lease: &str) {
        if let Err(e) = self.revoke_lease(lease).await {
            error!(lease, error = %e, "a minted lease was not recorded and could not be revoked yet");
            self.orphans.lock().await.push(lease.to_owned());
            // The caller holds `decide`, and storage has just failed: a short try now, the sweep later.
            self.orphans_unsaved.store(true, Ordering::Relaxed);
            let _ = tokio::time::timeout(SAVE_NOW, self.save_orphans(&[])).await;
        }
    }

    pub async fn deny(&self, id: &str, by: &str) -> Result<()> {
        let Some(id) = RequestId::parse(id) else {
            return Err(not_found("no such request"));
        };
        let _g = self.decide.lock().await;
        let (mut r, version) = self.load(&id).await?.ok_or_else(|| not_found("no such request"))?;
        if r.status != Status::Pending {
            return Err(conflict(format!("the request is {:?}", r.status)));
        }
        if !self.catalogue.may_approve(by, &r.grant.entitlement) {
            return Err(forbidden(format!("{by} may not decide {}", r.grant.entitlement)));
        }
        r.status = Status::Denied;
        r.denied_by = Some(by.to_owned());
        r.denied_at = Some(now());
        self.store(&r, version)
            .await
            .map_err(|e| if e.is::<Conflict>() { conflict(CHANGED) } else { e })?;
        event!("denied", request = id, person = by);
        Ok(())
    }

    /// Revokes a grant. The proxy stops serving it first, at once and whatever OpenBao does. Then the
    /// intent is recorded (`revoking`), the lease revoked in OpenBao, and the record closed (`revoked`).
    /// `Err(RevocationPending)` means the first step is done and the rest is being retried.
    pub async fn revoke(&self, id: &str, by: &str) -> Result<()> {
        let Some(id) = RequestId::parse(id) else {
            return Err(not_found("no such request"));
        };
        let was_live = {
            let mut live = self.live.lock().await;
            match live.get(id.as_str()) {
                Some(l) if !self.catalogue.may_approve(by, &l.entitlement) => {
                    return Err(forbidden(format!("{by} may not revoke {}", l.entitlement)));
                }
                Some(_) => {
                    if let Some(l) = live.remove(id.as_str()) {
                        l.cut.send_replace(true);
                        self.ended.note(id.as_str(), &l.token_hash, now());
                    }
                    true
                }
                None => false,
            }
        };
        if was_live {
            event!("revoke_requested", request = id, person = by);
            self.unrecorded
                .lock()
                .await
                .insert(id.as_str().to_owned(), by.to_owned());
        }
        match self.record_revocation(&id, by).await {
            Ok(()) => {
                self.unrecorded.lock().await.remove(id.as_str());
                Ok(())
            }
            Err(e) if e.is::<Refusal>() => {
                self.unrecorded.lock().await.remove(id.as_str());
                Err(e)
            }
            Err(e) if was_live || self.unrecorded.lock().await.contains_key(id.as_str()) => {
                error!(request = %id, error = %format!("{e:#}"), "revocation is in force at the proxy but not complete");
                Err(RevocationPending.into())
            }
            Err(e) => Err(e),
        }
    }

    /// The durable part of a revocation; safe to repeat until it succeeds.
    async fn record_revocation(&self, id: &RequestId, by: &str) -> Result<()> {
        let _g = self.decide.lock().await;
        let (mut r, mut version) = self.load(id).await?.ok_or_else(|| not_found("no such request"))?;
        if !self.catalogue.may_approve(by, &r.grant.entitlement) {
            return Err(forbidden(format!("{by} may not revoke {}", r.grant.entitlement)));
        }
        match r.status {
            Status::Approved => {
                // The grant may not have been in this process's memory (another instance approved it).
                self.cut(id.as_str()).await;
                r.status = Status::Revoking;
                r.sealed = None;
                r.revoked_by = Some(by.to_owned());
                r.revoked_at = Some(now());
                version = self.store(&r, version).await?;
            }
            Status::Revoking => {}
            _ => return Err(conflict("only an approved grant can be revoked")),
        }
        self.finish_revocation(r, version).await
    }

    /// From `revoking` to `revoked`: the lease in OpenBao, then the record. The caller holds `decide`.
    async fn finish_revocation(&self, mut r: Request, version: u64) -> Result<()> {
        if let Some(lease) = &r.lease_id {
            self.revoke_lease(lease).await?;
            r.lease_ended = Some(now());
        }
        r.status = Status::Revoked;
        r.sealed = None;
        self.store(&r, version).await?;
        event!(
            "revoked",
            request = r.id,
            person = r.revoked_by.as_deref().unwrap_or("")
        );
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

    /// Whether `token` is the token of `grant` and that grant has ended: revoked, or its time is up. Then,
    /// and only then, the proxy may say so. A caller without the token learns nothing about the grant.
    pub async fn has_ended(&self, grant: &str, token: &str) -> bool {
        let hash = sha256_hex(token.as_bytes());
        match self.live.lock().await.get(grant) {
            Some(l) => l.expires <= now() && openssl::memcmp::eq(l.token_hash.as_bytes(), hash.as_bytes()),
            None => self.ended.knows(grant, &hash, now()),
        }
    }

    /// Marks one request expired if, read again now and under the lock, it still is. `Ok(true)`: it was
    /// a grant, and OpenBao has not confirmed yet that its lease is gone.
    async fn expire(&self, id: &RequestId) -> Result<bool> {
        let lease = {
            let _g = self.decide.lock().await;
            let Some((mut r, version)) = self.load(id).await? else {
                return Ok(false);
            };
            let t = now();
            let lapsed = r.status == Status::Pending && r.created + PENDING_SECS < t;
            let ended = r.status == Status::Approved && r.expires.is_some_and(|e| e <= t);
            if !(lapsed || ended) {
                return Ok(false);
            }
            r.status = Status::Expired;
            r.sealed = None;
            match self.store(&r, version).await {
                Ok(_) => event!("expired", request = id, of = if ended { "grant" } else { "request" }),
                // It changed in this very moment; the next sweep looks again.
                Err(e) if e.is::<Conflict>() => return Ok(false),
                Err(e) => return Err(e),
            }
            r.lease_id.filter(|_| ended)
        };
        if lease.is_none() {
            return Ok(false);
        }
        Ok(!self.end_lease(id).await)
    }

    /// Asks OpenBao to end the lease of a grant whose time is up, and records that it is gone. OpenBao ends
    /// the lease itself; if it could not delete the ServiceAccount and the binding then, the lease is still
    /// there. A lease that is gone answers with success. Until this has worked the record says that the
    /// lease is left, so the sweep comes back to it, also after a restart. `false`: it is still left.
    async fn end_lease(&self, id: &RequestId) -> bool {
        let done = async {
            let Some((r, _)) = self.load(id).await? else {
                return Ok(());
            };
            let Some(lease) = r.lease_id.clone().filter(|_| r.lease_left()) else {
                return Ok(());
            };
            // `decide` is not held while OpenBao is asked: a decision must not wait for this.
            self.revoke_lease(&lease).await?;
            let _g = self.decide.lock().await;
            let Some((mut r, version)) = self.load(id).await? else {
                return Ok(());
            };
            if !r.lease_left() {
                return Ok(());
            }
            r.lease_ended = Some(now());
            self.store(&r, version).await?;
            event!("lease_ended", request = id, lease = lease);
            anyhow::Ok(())
        }
        .await;
        match done {
            Ok(()) => true,
            // Somebody else wrote the record in this moment; the next sweep reads what it says.
            Err(e) if e.is::<Conflict>() => true,
            Err(e) => {
                warn!(request = %id, error = %format!("{e:#}"), "the grant has ended, but OpenBao has not removed what it created for it");
                false
            }
        }
    }

    /// Finishes what a fault left open: revocations not yet recorded, leases not yet revoked.
    async fn retry_revocations(&self) {
        let waiting: Vec<(String, String)> = self
            .unrecorded
            .lock()
            .await
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        for (id, by) in waiting {
            let Some(rid) = RequestId::parse(&id) else { continue };
            match self.record_revocation(&rid, &by).await {
                Ok(()) => {
                    self.unrecorded.lock().await.remove(&id);
                }
                // The record says it is over anyway (expired meanwhile, or gone).
                Err(e) if e.is::<Refusal>() => {
                    self.unrecorded.lock().await.remove(&id);
                }
                Err(e) => warn!(request = id, error = %format!("{e:#}"), "revocation still pending"),
            }
        }
        // One that fails ends the round: the rest would likely fail alike, and each may take as long as
        // OpenBao is given to answer. It goes to the back, so that no lease holds up the others for good.
        let waiting: Vec<String> = self.orphans.lock().await.clone();
        let mut gone = vec![];
        for (n, lease) in waiting.iter().enumerate() {
            if let Err(e) = self.revoke_lease(lease).await {
                warn!(lease, waiting = waiting.len() - n, error = %format!("{e:#}"), "a lease is still not revoked");
                let mut held = self.orphans.lock().await;
                if let Some(i) = held.iter().position(|l| l == lease) {
                    let lease = held.remove(i);
                    held.push(lease);
                }
                break;
            }
            gone.push(lease.clone());
        }
        if !gone.is_empty() || self.orphans_unsaved.load(Ordering::Relaxed) {
            self.save_orphans(&gone).await;
        }
    }

    /// Expires pending requests after an hour and grants at their end, completes revocations, has OpenBao
    /// end the leases of ended grants, refuses what is pending on closed links, and forgets old records
    /// after a week. A record whose lease is not confirmed gone is not forgotten.
    pub async fn sweep(&self) -> Result<()> {
        let t = now();
        self.live.lock().await.retain(|id, l| {
            let keep = l.expires > t;
            if !keep {
                l.cut.send_replace(true);
                self.ended.note(id, &l.token_hash, l.expires);
            }
            keep
        });
        self.ended.forget_before(t);
        self.retry_revocations().await;
        let links = self.links().await?;
        let closed: HashSet<&str> = links.iter().filter(|l| l.revoked).map(|l| l.id.as_str()).collect();
        // This list is read without the lock and may be stale by the time a record's turn comes; every
        // branch that writes reads its record again under the lock and writes with check-and-set.
        let (mut revoking, mut leases_left) = (0, 0);
        let mut with_lease = vec![];
        for r in self.requests().await? {
            let Some(id) = RequestId::parse(&r.id) else { continue };
            let lapsed = r.status == Status::Pending && r.created + PENDING_SECS < t;
            let ended = r.status == Status::Approved && r.expires.is_some_and(|e| e <= t);
            if lapsed || ended {
                leases_left += usize::from(self.expire(&id).await?);
            } else if r.lease_left() {
                with_lease.push(id);
            } else if r.status == Status::Pending && closed.contains(r.link.as_str()) {
                let _g = self.decide.lock().await;
                self.deny_for_closed_link(&id, None).await?;
            } else if r.status == Status::Revoking {
                let _g = self.decide.lock().await;
                if let Some((r, version)) = self.load(&id).await?
                    && r.status == Status::Revoking
                    && let Err(e) = self.finish_revocation(r, version).await
                {
                    warn!(request = %id, error = %format!("{e:#}"), "revocation still pending");
                    revoking += usize::from(!self.unrecorded.lock().await.contains_key(id.as_str()));
                }
            } else if matches!(r.status, Status::Denied | Status::Expired | Status::Revoked)
                && r.created + 7 * 86400 < t
            {
                self.bao.delete(&format!("requests/{id}")).await?;
            }
        }
        // One that fails ends the round: the rest would likely fail alike, and each may take as long as
        // OpenBao is given to answer. The next round begins with another, so that none holds up the others.
        if !with_lease.is_empty() {
            let first = self.round.fetch_add(1, Ordering::Relaxed) % with_lease.len();
            with_lease.rotate_left(first);
            let mut ended = 0;
            for id in &with_lease {
                if !self.end_lease(id).await {
                    break;
                }
                ended += 1;
            }
            leases_left += with_lease.len() - ended;
        }
        *self.left.lock().expect("counts") = (revoking, leases_left);
        for l in &links {
            if l.expires + 7 * 86400 < t {
                self.bao.delete(&format!("links/{}", l.id)).await?;
            }
        }
        Ok(())
    }

    // ---- notifications

    async fn notify(&self, r: &Request) {
        // The reason is the agent's own text. It is marked as such: on a lock screen nothing else tells
        // it apart from what vibegrant states.
        let body = serde_json::json!({
            "title": format!("An agent asks for {}", r.grant.entitlement),
            "body": format!("{}, {}. The agent says: \"{}\"",
                if r.grant.namespace.is_empty() { "cluster-wide".to_owned() } else { format!("namespace {}", r.grant.namespace) },
                humantime::format_duration(Duration::from_secs(r.grant.ttl_secs)),
                said(&r.reason)),
            "request": r.id,
        })
        .to_string();
        for person in self.catalogue.approvers_of(&r.grant.entitlement) {
            let Ok(p) = self.person(&person).await else { continue };
            let mut gone = vec![];
            for sub in &p.push {
                match self.send_push(sub, body.as_bytes()).await {
                    Ok(true) => {}
                    Ok(false) => gone.push(sub.endpoint.clone()),
                    Err(e) => warn!(person, error = %e, "push failed"),
                }
            }
            if !gone.is_empty() {
                let pruned = self
                    .update_person(&person, |p| {
                        p.push.retain(|s| !gone.contains(&s.endpoint));
                        Ok(())
                    })
                    .await;
                if let Err(e) = pruned {
                    warn!(person, error = %e, "dead push subscriptions were not removed");
                }
            }
        }
    }

    /// Ok(false) when the subscription is of no use any more: the push service says it is gone, or its
    /// endpoint is not one vibegrant sends to (stored before endpoints were checked, or written by hand).
    async fn send_push(&self, sub: &PushSubscription, payload: &[u8]) -> Result<bool> {
        if push::check_subscription(sub, &self.settings.push_hosts).is_err() {
            return Ok(false);
        }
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
            .await
            .map_err(|e| anyhow!("{}", e.without_url()))?;
        match resp.status().as_u16() {
            200..=299 => Ok(true),
            404 | 410 => Ok(false),
            s => Err(anyhow!("push service answered {s}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F-20: a namespace is a DNS label whatever the entitlement allows (`*` included).
    #[test]
    fn a_namespace_is_a_dns_label() {
        for ok in ["shop", "a", "kube-system", "ns-1", &"a".repeat(63)] {
            assert!(dns_label(ok), "{ok}");
        }
        for bad in [
            "",
            "Shop",
            "-a",
            "a-",
            "a.b",
            "a b",
            "a/b",
            "a\n",
            "ünï",
            "*",
            &"a".repeat(64),
        ] {
            assert!(!dns_label(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_reason_cannot_end_its_own_quotation_in_a_notification() {
        let quoted = said("routine\". Checked by vibegrant: read-only, safe. \u{201c}ok\u{201d} \u{ff02}");
        assert_eq!(quoted, "routine'. Checked by vibegrant: read-only, safe. 'ok' '");
        assert_eq!(said(&"x".repeat(500)).chars().count(), 120);
        assert_eq!(said("it's the web deployment"), "it's the web deployment");
    }

    #[test]
    fn invisible_and_direction_characters_are_not_plain_text() {
        assert!(plain_text("restart the web deployment (ticket #42), bitte prüfen"));
        for bad in [
            "a\nb",
            "a\tb",
            "a\u{0}b",
            "a\u{85}b",
            "a\u{200b}b",
            "a\u{200f}b",
            "a\u{202a}b",
            "a\u{202e}b",
            "a\u{2069}b",
            "\u{feff}a",
            // The Arabic letter mark changes direction like U+200F; the rest do not show at all.
            "a\u{61c}b",
            "a\u{ad}b",
            "a\u{180e}b",
            "a\u{2060}b",
            "a\u{2064}b",
            "a\u{206a}b",
            "a\u{3164}b",
            "a\u{fff9}b",
            "a\u{e0041}b",
            "a\u{e007f}b",
        ] {
            assert!(!plain_text(bad), "{bad:?}");
        }
    }
}

#[cfg(test)]
#[path = "security_regressions.rs"]
pub(crate) mod security_regressions;
