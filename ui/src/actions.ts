// What the app does: loading, routing, and every action of a person, each with its four phases (pressed, working with
// what it waits for, the result in words, the resting state). Approve is never optimistic. Deny, stop and close show at
// once and roll back with the reason if the server refuses.
import { ApiError, Changed, Plain, explain, on, server } from "./api";
import type { Explained } from "./api";
import { clean, isHighKind, nameOf, settingsOf } from "./model";
import type { LinkSetup, Req } from "./model";
import { at as addr, APP } from "./root";
import { LO, LU, O, S, U, chosen, emit, homeOf, isOpen, kind, lui, me, moreOpen, request, shown, shownId, toast, ui, waitingOn } from "./state";
import type { Arm, Note, PushState, Result, Ui, View } from "./state";
import { calm, dur, now, parseDur } from "./time";
import { assertPasskey, b64u, cancelCeremony, inCeremony } from "./webauthn";

export const errNote = (lead: string, e: unknown, undone?: string): Note => ({ kind: "err", lead, ...explain(e, undone) });
const $ = (sel: string): HTMLElement | null => document.querySelector<HTMLElement>(sel);
/** Moves the keyboard focus, after the tree was drawn. */
export const focus = (sel: string): void => { $(sel)?.focus({ preventScroll: true }); };
const store = {
  get: (key: string): string | null => { try { return localStorage.getItem(key); } catch { return null; /* private mode */ } },
  set: (key: string, value: string): void => { try { localStorage.setItem(key, value); } catch { /* private mode */ } },
};
async function sha256(text: string): Promise<Uint8Array> { return new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text))); }
const hex = (bytes: Uint8Array): string => [...bytes].map((b) => b.toString(16).padStart(2, "0")).join("");

// ---------------------------------------------------------------- loading, and the state sign in the masthead

let pollTimer = 0, inflight = 0, syncHold = 0;
function schedule(): void {
  clearTimeout(pollTimer);
  if (S.phase !== "app" || document.hidden) return;
  const busy = S.requests.some((r) => r.status === "pending" || (r.status === "approved" && !r.delivered)) || S.links.some(isOpen);
  // on an access that waits for its next stage (the agent to ask, another person to approve) the view follows within two seconds
  const x = S.view === "request" ? shown() : null;
  const watching = S.view === "request" && !!S.stage && (["ready", "ask", "mine"].includes(S.stage.stage) || (S.stage.stage === "live" && !!x?.r && !x.r.delivered));
  pollTimer = window.setTimeout(() => refresh({ poll: true }), S.stale ? 8000 : watching ? 2000 : busy ? 5000 : 20000);
}
function setSync(state: typeof S.sync): void {
  clearTimeout(syncHold);
  S.sync = state;
  if (state === "done") syncHold = window.setTimeout(() => setSync("live"), 1400);
  emit();
}
/** Loads the current state. Answers that arrive out of order are dropped; a failure never clears the screen. */
export async function refresh({ manual = false, poll = false } = {}): Promise<void> {
  if (!S.me) return;
  if (poll && inflight) { schedule(); return; }
  const seq = ++S.seq;
  if (manual) setSync("busy");
  const slow = manual ? 0 : window.setTimeout(() => { if (S.me && !S.stale) setSync("busy"); }, 500);
  inflight++;
  try {
    // the lists do not depend on the health answer: without one, what was known stays
    const [rs, ls, health] = await Promise.all([server.requests(), server.links(), server.health().catch(() => null)]);
    if (!S.me || seq < S.applied) return;
    S.applied = seq;
    S.requests = rs; S.links = ls; S.loaded = true;
    if (health) S.minting = health.minting || null;
    for (const map of [O, LO]) {
      for (const [id, o] of map) {
        if (o.wait) { const cur = rs.find((r) => r.id === id); if (!cur || cur.status !== "approved") map.delete(id); continue; }
        if (!o.hold && o.seq < seq) map.delete(id);
      }
    }
    const was = S.stale;
    S.stale = null; S.lastOk = now();
    if (was) {
      toast(was.down === "offline" ? "Back online. The lists are live again." : was.down === "storage" ? "Storage (OpenBao) is back. The lists are live again." : "vibegrant answers again. The lists are live.");
      for (const u of [...U.values(), ...LU.values()]) if (u.note && u.note.down) u.note = null;
    }
    setSync(manual ? "done" : "live");
    S.firstPaint = false;
  } catch (e) {
    if (!S.me || (e instanceof ApiError && e.status === 401)) return;
    if (seq >= S.applied) { S.stale = explain(e, ""); setSync("stale"); }
  } finally {
    clearTimeout(slow);
    inflight--;
    // an older, slow update must not leave "Updating" standing
    if (!inflight && S.me && S.sync === "busy") setSync(S.stale || !S.lastOk ? "stale" : "live");
    schedule();
  }
}
on.signedOut = () => { if (S.me) sessionEnded(); };
// storage is down: say so at once, not at the next poll
on.unavailable = () => { if (S.me && !S.stale) setTimeout(() => refresh(), 0); };

// ---------------------------------------------------------------- views

/** Where Escape and the back link lead from a deeper view. */
const parentHash = (): string | null => (S.view === "request" ? homeOf(shown()) : S.view === "give" ? "now" : null);
const DEPTH: Partial<Record<View, number>> = { request: 2, give: 2 };
/** Every view answers one question. All are addressable by the URL hash, so Back works. */
export function route(): void {
  const h = location.hash.replace(/^#/, "");
  const m = h.match(/(?:^|&)(r|a|l)=([\w-]{1,64})/);
  const prev = S.view;
  const view: View = m ? "request" : h === "give" || h === "history" || h === "settings" ? h : "now";
  const target = m && m[1] === "r" ? m[2]! : null, access = m && m[1] !== "r" ? m[2]! : null;
  const linkOnly = !!m && m[1] === "l";
  if (prev === "request") S.left = shownId() || S.target || S.access;
  const asked = !!m && (target !== S.target || access !== S.access || linkOnly !== S.linkOnly);
  if (target !== S.target || access !== S.access || linkOnly !== S.linkOnly) { S.linkOnly = linkOnly; S.target = target; S.access = access; S.stage = null; S.follow = null; }
  if (view === "request" && prev !== "request") S.from = prev === "history" ? "history" : prev === "now" || prev === "give" ? "now" : null;
  // coming to an access from a list starts at its current stage, not at the request the view followed last time
  if (view !== "request" || prev !== "request") { S.follow = null; S.stage = null; }
  S.view = view;
  if (S.phase !== "app") return;
  // leaving an access: what was open in it (a result, a confirmation) does not wait there for the next visit
  if (prev === "request" && (view !== "request" || asked)) {
    for (const u of U.values()) { u.result = null; u.arm = null; u.edit = false; }
    for (const u of LU.values()) { u.arm = null; u.note = null; }
  }
  // a notice about a request has done its job when that request (or the home view, which lists it) is on screen
  S.toasts = S.toasts.filter((t) => !t.go || !(view === "now" || t.go === location.hash));
  if (prev && (prev !== view || asked) && (view === "request" || view === "give")) S.toasts = S.toasts.filter((t) => t.err || t.go);
  // the new view says what it is with a short move from the side it came from
  if (prev !== view) S.motion = prev && !calm() ? { back: (DEPTH[view] || 1) < (DEPTH[prev] || 1) } : null;
  emit();
  if (prev !== view) {
    window.scrollTo(0, 0);
    // its heading gets the focus (a screen reader reads it), or the row of the access that was left
    const row = prev === "request" && S.left ? $(`#view-${view} #r-${S.left} .row, #view-${view} #l-${S.left} .row`) : null;
    if (row) { row.focus({ preventScroll: true }); row.scrollIntoView({ block: "nearest" }); }
    else if (prev) focus("#h-" + view);
  }
  // an access from a notification may be newer than the lists: load them now, and decide only then that it is missing
  if (view === "request" && asked) { S.seeking = !shown(); refresh().then(() => { S.seeking = false; emit(); }); }
  if (view === "settings" || view === "now") readPush().then((p) => { if (S.me && !S.push.busy) { S.push = { ...p, note: S.push.note }; emit(); } });
  schedule();
}

function tick(): void {
  if (S.phase !== "app" || document.hidden) return;
  const t = now();
  // something ran out: show it as ended at once, then ask the server
  if (t >= S.edge) { emit(); refresh(); } else if (t >= S.linkEdge) emit();
  const end = sessionEnd();
  if (end && end - t < 300 && end - t > 0 && S.warned !== end) { S.warned = end; toast("Your sign-in ends in 5 minutes. After that you sign in again with your passkey.", { ms: 12000 }); emit(); }
}

// ---------------------------------------------------------------- signing in and out

const SINCE = "vibegrant-since";
export const storedName = (): string => store.get("vibegrant-name") || "";
export function rememberName(name: string): void { store.set("vibegrant-name", name); store.set(SINCE, JSON.stringify({ person: name, at: Date.now() })); }
/** When this sign-in ends, if it was made in this browser (the server does not say). */
export function sessionEnd(): number | null {
  try {
    const v = JSON.parse(store.get(SINCE) || "null") as { person: string; at: number } | null;
    return v && S.me && v.person === S.me.person && v.at + 12 * 3600e3 > Date.now() ? Math.floor(v.at / 1000) + 12 * 3600 : null;
  } catch { return null; }
}
const NAMED = /(?:^#|&)[ral]=/; // the address names one access (a notification led here)

/** Loads the person and the lists, then shows the app. `welcome`: the sign-in went through the form a moment ago. */
export async function enter(welcome = ""): Promise<void> {
  S.firstPaint = true;
  S.me = await server.me();
  if (S.keep && S.keep.person === S.me.person) for (const [id, ttl] of S.keep.ttl) ui(id).ttl = ttl;
  S.keep = null;
  const [, push] = await Promise.all([refresh(), readPush().catch((): PushState => ({ state: "off" }))]);
  if (!S.me) return;
  S.push = push;
  S.phase = "app";
  S.view = ""; // so that the first route() counts as a change of view
  route();
  // a first sign-in is answered by the "Get ready" list (its first line: passkey created); nothing covers it
  if (welcome && !stepsState().fresh) { toast(welcome); emit(); }
  // No lesson before the app: every sign has its words beside it, and the key to the signs is in Settings.
  if (pushSupported()) navigator.serviceWorker.register(addr("sw.js"), { scope: APP }).catch(() => {});
}
export async function boot(): Promise<void> {
  const slow = setTimeout(() => { S.bootSlow = true; emit(); }, 400);
  S.phase = "boot"; S.bootFail = null;
  emit();
  try {
    await enter();
  } catch (e) {
    S.me = null;
    if (e instanceof ApiError && e.status === 401) leave("");
    else { S.phase = "fail"; S.bootFail = explain(e, ""); }
  } finally {
    clearTimeout(slow);
    S.bootSlow = false;
    emit();
  }
}
/** Signed out: nothing of the person stays on screen or in memory. */
export function leave(flash: string): void {
  cancelCeremony();
  clearTimeout(pollTimer);
  Object.assign(S, {
    me: null, loaded: false, requests: [], links: [], minting: null, issued: new Map(), access: null, target: null, stage: null, follow: null, prefill: null, knownAsks: null, bumped: false,
    stepsSeen: false, stepsOpen: false, linkOnly: false, stale: null, firstPaint: true, from: null, making: null, makeNote: null, legend: null, say: "",
    lists: { need: [], mine: [], live: [], past: [], ready: [], unused: [] }, push: { state: "checking" }, view: "", phase: "signin",
  });
  S.toasts = S.toasts.filter((t) => t.err);
  U.clear(); LU.clear(); O.clear(); LO.clear();
  // the next sign-in starts at Home, unless a notification asked for one access: that target survives the sign-in
  if (!NAMED.test(location.hash) && location.hash) { try { history.replaceState(null, "", location.pathname); } catch { /* keep the hash */ } }
  // a notification led here: say that the request is kept and opens after the sign-in
  S.flash = flash || (NAMED.test(location.hash) ? "Sign in to open the request from your notification. It opens right after." : "");
  emit();
}
function sessionEnded(): void {
  if (!S.me) return;
  const approving = [...U.values()].some((u) => u.busy && u.busy.what === "approve");
  const ttl = new Map<string, number>();
  for (const [id, u] of U) if (u.ttl) ttl.set(id, u.ttl);
  const person = S.me.person;
  leave(approving ? "Your sign-in ended before the approval went through. Nothing was approved. Sign in, then approve again."
    : "Your sign-in has ended (it lasts 12 hours). Sign in again to go on.");
  S.keep = { person, ttl };
}
/** Throws what `explain` can put into words. */
export async function signOut(): Promise<void> {
  await server.logout();
  leave("You are signed out.");
}

// ---------------------------------------------------------------- one request: approve, deny, stop

function showResult(id: string, res: Omit<Result, "at">): void {
  ui(id).result = { ...res, at: performance.now() };
  emit();
  focus("#req .result");
  window.scrollTo(0, 0);
}
const same = (g: { ttl_secs: number; entitlement: string; namespace: string; key_fingerprint: string } | undefined, r: Req, ttl: number): boolean =>
  !!g && g.ttl_secs === ttl && g.entitlement === r.entitlement && (g.namespace || "") === (r.namespace || "") && g.key_fingerprint === r.key_fingerprint;

export async function approve(id: string): Promise<void> {
  const r = request(id), u = ui(id);
  if (!r || u.busy || kind(r) !== "ask") return;
  const ttl = chosen(r, u);
  u.note = null; u.arm = null; u.kept = null; u.busy = { what: "approve", phase: "prepare" };
  emit();
  try {
    const start = await server.approveStart(id, ttl < r.ttl_seconds ? `${ttl}s` : null);
    if (u.busy.cancelled) throw new DOMException("cancelled", "AbortError");
    // The view said exactly what would be approved. If the server prepared anything else, stop before the passkey.
    if (!same(start.summary?.grant, r, ttl)) throw new Changed("the request on the server differs from the one on screen");
    u.busy = { what: "approve", phase: "passkey" }; emit();
    const credential = await assertPasskey(start);
    u.busy = { what: "approve", phase: "send" }; emit();
    const res = await server.actFinish(start.ceremony, credential);
    const done = res.status === "approved";
    // The server confirmed it: show its answer at once, then replace it with the next full update.
    O.set(id, { patch: { status: res.status, approved_by_me: true, approvals: [...r.approvals, me().person], approval_times: [...r.approval_times, now()], ttl_seconds: ttl, expires: done ? now() + ttl : null }, seq: S.seq });
    u.busy = null; u.ttl = undefined; u.edit = false;
    // how many approvals there are is at the gate of the picture
    showResult(id, done ? { kind: "approved", word: "Approved", text: "" } : { kind: "waiting", word: "Waiting", text: "" });
    refresh();
  } catch (e) {
    u.busy = null;
    u.note = errNote("Not approved.", e, "Nothing was approved.");
    if (u.note.code === "conflict") {
      // Another approver chose a shorter time, or decided it: load it again and say what changed.
      await refresh();
      const fresh = request(id);
      const what = !fresh || fresh.status !== "pending" ? "It is no longer waiting."
        : fresh.ttl_seconds !== r.ttl_seconds ? `Another approver shortened it: it is now for ${dur(fresh.ttl_seconds)}, not ${dur(r.ttl_seconds)}.`
          : fresh.approvals.length !== r.approvals.length ? "Another person approved it in the meantime."
            : "The confirmation was out of date.";
      u.ttl = undefined; u.edit = false;
      u.note = { kind: "err", lead: "Not approved.", code: "conflict", raw: String((e as Error).message || ""), text: `This request changed while you were confirming. ${what} Nothing was approved. Look at it again and decide.` };
    }
    emit();
    if (u.note.gone || u.note.down || u.note.code === "mint_failed" || u.note.code === "mint_unanswered") refresh();
  }
}
/** Deny and stop (revoke): the result shows at once; if the server refuses, the request comes back with the reason. */
export async function settle(id: string, what: "deny" | "revoke", closeToo = ""): Promise<void> {
  const r = request(id), u = ui(id);
  if (!r || u.busy) return;
  const done = what === "deny" ? "Denied" : "Stopped";
  u.arm = null; u.note = null; u.kept = null; u.busy = { what }; u.edit = false;
  const o = { patch: (what === "deny" ? { status: "denied", denied_by: me().person } : { status: "revoked" }) as Partial<Req>, hold: true, seq: Infinity, wait: false };
  O.set(id, o);
  u.fresh = { what: o.patch.status as string, at: performance.now() };
  const here = shownId() === id;
  if (here) showResult(id, { kind: o.patch.status as string, word: done, pending: true, text: "" });
  else { emit(); focus("#h-now"); }
  try {
    const res = what === "deny" ? await server.deny(id) : await server.revoke(id);
    o.hold = false; o.seq = S.seq; u.busy = null;
    if (u.result) u.result.pending = false;
    // The proxy has cut the agent off; the record follows when OpenBao and the storage allow. Until the server reports
    // that, the list would still say "approved": keep showing what is true for the agent.
    if (res && res.code === "revocation_pending") { o.patch = { status: "revoking", revoked_by: me().person, revoked_at: now() }; o.wait = true; }
    if (!here) toast(what === "deny" ? `Denied ${nameOf(r)}.` : `Stopped ${nameOf(r)}. The agent has lost this access.`);
    emit();
    if (closeToo) await closeLink(closeToo, true);
    refresh();
  } catch (e) {
    O.delete(id);
    u.busy = null; u.fresh = null; u.result = null;
    const x = explain(e, what === "deny" ? "The request is still waiting." : "The access is still active.");
    u.note = { kind: "err", where: "minor", lead: `Not ${done.toLowerCase()}.`, ...x };
    if (!here) toast(`Not ${done.toLowerCase()}: ${nameOf(r)}. ${x.text}`, { err: true });
    emit();
    refresh();
  }
}

// ---------------------------------------------------------------- what a person does on the access view, short of the server

const KEPT: Record<Arm, string> = { deny: "Nothing was denied.", revoke: "The access keeps running.", close: "The link stays open." };
/** The state of one request or link changes under the person's hand: `change` it, draw, and keep the focus on `key`. */
export function touch(id: string, isLink: boolean, change: (u: Ui) => void, key?: string): void {
  const u = isLink ? lui(id) : ui(id);
  u.kept = null;
  change(u);
  emit();
  if (key) focus(`#req [data-k="${key}"]`);
}
export const arm = (id: string, isLink: boolean, what: Arm): void => touch(id, isLink, (u) => { u.arm = what; u.edit = false; if (u.note && (u.note.where === "minor" || u.note.where === "copy")) u.note = null; }, "keep");
export const keep = (id: string, isLink: boolean): void => touch(id, isLink, (u) => { u.kept = u.arm ? KEPT[u.arm] : null; u.arm = null; }, "arm");
export function toggleMore(id: string, isLink: boolean): void {
  touch(id, isLink, (u) => { u.more = !moreOpen(u); }, "more");
  document.getElementById("m-" + id)?.scrollIntoView({ block: "nearest", behavior: calm() ? "auto" : "smooth" });
}
export function toggleEdit(id: string): void {
  touch(id, false, (u) => { u.edit = !u.edit; u.arm = null; });
  focus(ui(id).edit ? "#req .presets input:checked" : '#req [data-k="edit"]');
}
export const toggleTip = (id: string, mark: string): void => touch(id, false, (u) => { u.tip = u.tip === mark ? null : mark; }, "tip-" + clean(mark));
export function cancelApprove(id: string): void {
  const u = ui(id);
  if (u.busy) { u.busy.cancelled = true; if (u.busy.phase === "prepare") u.busy.phase = "cancelling"; }
  cancelCeremony();
  emit();
}
export const done = (): void => { location.hash = S.from || "now"; };
/** The same settings again: set-up opens with them chosen, one press and the passkey away. */
export function again(linkId: string): void {
  const l = S.links.find((x) => x.id === linkId);
  if (!l) return;
  S.prefill = settingsOf(l);
  location.hash = "give";
}

// ---------------------------------------------------------------- links

/** `quiet`: the close is part of a stop that the view already shows; it gets no notice of its own. */
export async function closeLink(id: string, quiet = false): Promise<void> {
  const l = S.links.find((x) => x.id === id), u = lui(id);
  if (!l || u.busy) return;
  u.arm = null; u.note = null; u.kept = null; u.busy = { what: "close" };
  const o = { patch: { usable: false, _closed: true }, hold: true, seq: Infinity };
  LO.set(id, o);
  u.fresh = { what: "closed", at: performance.now() };
  const names = l.entitlements.map(clean).join(", ");
  const refused = waitingOn(id);
  const here = S.view === "request" && (S.access === id || shown()?.l?.id === id);
  if (here) S.stage = null; // my own action: the view says it itself
  emit();
  if (here) focus("#h-request");
  try {
    await server.linkRevoke(id);
    o.hold = false; o.seq = S.seq; u.busy = null;
    S.issued.delete(id);
    if (!quiet) toast(`Closed the link for ${names}.${refused ? ` ${refused === 1 ? "1 waiting request was" : `${refused} waiting requests were`} refused.` : " It takes no new requests."}`);
    emit();
    refresh();
  } catch (e) {
    LO.delete(id);
    u.busy = null; u.fresh = null;
    const x = explain(e, "The link is still open.");
    u.note = { kind: "err", where: "minor", lead: "Not closed.", ...x };
    toast(`Not closed: the link for ${names}. ${x.text}`, { err: true });
    emit();
    refresh();
  }
}
export async function copyLink(id: string): Promise<void> {
  const url = S.issued.get(id), u = lui(id);
  if (!url) return;
  let ok = false;
  try { await navigator.clipboard.writeText(url); ok = true; } catch { ok = false; }
  u.kept = null;
  if (ok) {
    u.copied = true; u.fresh = { what: "copied", at: performance.now() }; u.note = { where: "copy", kind: "ok", lead: "Copied.", text: "Now paste it to your agent." };
    setTimeout(() => { u.copied = false; emit(); }, 4000);
  }
  else u.note = { where: "copy", kind: "err", lead: "Not copied.", text: "The browser did not allow it. The link is selected: copy it by hand." };
  emit();
  if (!ok) { const area = document.getElementById("link-url") as HTMLTextAreaElement | null; if (area) { area.focus(); area.select(); } }
}
/** On a phone the agent is usually in another app or on another device: hand the link to the share sheet. */
export async function shareLink(id: string): Promise<void> {
  const url = S.issued.get(id), u = lui(id);
  if (!url) return;
  u.kept = null;
  try {
    await navigator.share({ title: "vibegrant link", text: url });
    u.copied = true; u.note = { where: "copy", kind: "ok", lead: "Shared.", text: "" };
  } catch (e) {
    if ((e as Error | null)?.name === "AbortError") return; // the person closed the sheet
    u.note = { where: "copy", kind: "err", lead: "Not shared.", text: "The share sheet did not open. Use Copy instead." };
  }
  emit();
}
/**
 * What one press on Home makes: a link that offers every kind this person may grant, without the high-risk ones, for
 * 3 requests (a wrong pick or a denial does not force a new link) within 15 minutes. People do not know up front
 * what their agent needs: the agent picks among what the link offers, and the decision view shows what it picked.
 */
export const defaultSetup = (): LinkSetup => ({ entitlements: me().entitlements.filter((e) => !isHighKind(e)).map((e) => e.name), max_requests: 3, valid: "15m" });
export function giveNow(): void {
  const d = defaultSetup();
  // only high-risk kinds to give: nothing is offered without being chosen
  if (!d.entitlements.length) { location.hash = "give"; return; }
  makeLink(d, "home");
}
/**
 * Creates the link and goes straight to its access view (stage "link ready"). The link text stays in memory for the
 * life of this page, so that Copy works again from that view; it is never written to storage.
 */
export async function makeLink(setup: LinkSetup, from: "home" | "give"): Promise<void> {
  if (S.making) return;
  S.makeNote = null;
  const step = (phase: "prepare" | "passkey" | "send") => { S.making = { from, phase }; emit(); };
  step("prepare");
  try {
    const start = await server.linkStart(setup);
    step("passkey");
    const credential = await assertPasskey(start);
    step("send");
    const res = await server.actFinish(start.ceremony, credential);
    // the server names a link by the SHA-256 of its secret part; so can this page, without asking
    const text = String(res.url);
    const id = await sha256(text.split("/l/")[1] || "").then(hex, () => "");
    if (id && !S.links.some((l) => l.id === id)) {
      S.links = [...S.links, { id, created_by: me().person, created: now(), expires: now() + parseDur(setup.valid), entitlements: setup.entitlements, max_requests: setup.max_requests, used: 0, usable: true, revoked: false }];
    }
    if (id) S.issued.set(id, text);
    S.making = null;
    const steps = stepsState(); if (!steps.first) saveSteps({ ...steps, made: true });
    if (!id) { await refresh(); location.hash = "now"; return; }
    // from the chooser the finished form leaves the history; from Home the access is one step forward, and Back returns to Home
    try { if (S.view === "give") history.replaceState(null, "", "#a=" + id); else history.pushState(null, "", "#a=" + id); } catch { location.hash = "a=" + id; }
    route();
    focus('#req [data-k="share"], #req [data-k="copy"]');
    refresh();
  } catch (e) {
    S.making = null;
    S.makeNote = { from, note: errNote("No link was made.", e, "") };
    emit();
  }
}

// ---------------------------------------------------------------- the first day, the legend

/** Which steps of the first-day list are done or skipped, per person, on this device. */
export interface Steps { fresh?: boolean; done?: boolean; made?: boolean; install?: string; push?: string; first?: string }
const stepsKey = (person: string): string => "vibegrant-steps-" + person;
export function stepsState(): Steps { try { return (JSON.parse(store.get(stepsKey(me().person)) || "{}") as Steps | null) || {}; } catch { return {}; } }
export function saveSteps(v: Steps, person = me().person): void { store.set(stepsKey(person), JSON.stringify(v)); }
export function openLegend(first: boolean): void {
  S.legend = { first };
  store.set("vibegrant-legend-" + me().person, "1");
  // the sheet is the top layer: it gets a place in the history, so that Back closes the sheet and leaves the page
  try { history.pushState({ vgLegend: 1 }, ""); } catch { /* without the entry Back behaves as before */ }
  emit();
}
/** The sheet was closed by its own controls: take its place out of the history again. */
export function legendClosed(): void {
  try { if ((history.state as { vgLegend?: number } | null)?.vgLegend) history.back(); } catch { /* nothing to take out */ }
}

// ---------------------------------------------------------------- notifications

export const pushSupported = (): boolean => "serviceWorker" in navigator && "PushManager" in window && "Notification" in window;
export const PUSH_TEXT: Record<PushState["state"], string> = {
  checking: "Checking",
  on: "This device tells you when an agent asks.",
  off: "You see a request only while vibegrant is open.",
  unknown: "Cannot check right now: the list of devices did not load.",
  blocked: "Blocked by this browser. Allow notifications for this site in the browser settings, then turn on here.",
  unsupported: "Not possible in this browser. On an iPhone or iPad, add vibegrant to the home screen first and open it from there.",
};
async function browserSub(): Promise<PushSubscription | null> {
  try {
    const reg = await navigator.serviceWorker.getRegistration(APP);
    return reg ? await reg.pushManager.getSubscription() : null;
  } catch { return null; }
}
/**
 * The true state: the server's list of devices that get this person's notifications, and whether this device is one
 * of them (the server names a device by the first 16 hex digits of the SHA-256 of its push address; so can this
 * device). A device that was added with a stolen sign-in would show in that list.
 */
async function readPush(): Promise<PushState> {
  const devices = await server.pushList().catch(() => null);
  if (!pushSupported()) return { state: "unsupported", devices, here: null };
  const sub = await browserSub();
  const here = sub && window.crypto && crypto.subtle ? await sha256(sub.endpoint).then((d) => hex(d.slice(0, 8)), () => null) : null;
  if (Notification.permission === "denied") return { state: "blocked", devices, here: null };
  if (sub && devices && devices.some((d) => d.id === here)) return { state: "on", devices, here };
  if (sub && !devices) return { state: "unknown", devices, here };
  return { state: "off", devices, here: null };
}
async function reloadPush(note: Note | null): Promise<void> {
  const p = await readPush();
  if (!S.me) return;
  S.push = { ...p, note };
  emit();
}
export async function togglePush(): Promise<void> {
  const p = S.push;
  if (p.busy || p.state === "checking") return;
  if (p.state === "unsupported") { p.note = { kind: "err", lead: "Not turned on.", text: PUSH_TEXT.unsupported }; emit(); return; }
  const turnOn = p.state !== "on";
  p.busy = true; p.note = null; emit();
  let note: Note | null = turnOn ? null : { kind: "ok", lead: "Turned off.", text: "Turn the switch on again to undo." }; // "On" at the switch is the answer to turning on
  try {
    if (turnOn) {
      const reg = await navigator.serviceWorker.register(addr("sw.js"), { scope: APP });
      const perm = await Notification.requestPermission();
      if (perm !== "granted") throw new Plain(perm === "denied" ? PUSH_TEXT.blocked : "You closed the browser's question without allowing notifications. Press the switch again and choose Allow.");
      await Promise.race([navigator.serviceWorker.ready, new Promise((ok) => setTimeout(ok, 4000))]);
      // a subscription that vibegrant does not hold for this person (another person's, or a dropped one) is not reused
      let sub = await reg.pushManager.getSubscription();
      if (sub) await sub.unsubscribe();
      sub = await reg.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: b64u.toBuf(me().vapid) });
      const j = sub.toJSON();
      try { await server.pushAdd({ endpoint: j.endpoint || "", p256dh: j.keys?.p256dh || "", auth: j.keys?.auth || "" }); } catch (e) { await sub.unsubscribe().catch(() => {}); throw e; }
    } else {
      const sub = await browserSub();
      if (sub) { await server.pushRemove({ endpoint: sub.endpoint }); await sub.unsubscribe(); }
    }
  } catch (e) {
    const raw = String((e as Error | null)?.message || "");
    const x: Pick<Explained, "text" | "raw"> = (e as Error | null)?.name === "NotAllowedError" ? { text: PUSH_TEXT.blocked, raw }
      : e instanceof ApiError && e.code === "conflict" ? { text: "Notifications are already on for 10 devices. Remove one from the list below, then turn on here.", raw }
        : explain(e, "");
    note = { kind: "err", lead: turnOn ? "Not turned on." : "Not turned off.", ...x };
  }
  await reloadPush(note);
}
/** Removes one device from the list: this one (the same as turning off here), or another one. */
export async function removeDevice(id: string): Promise<void> {
  const p = S.push;
  if (p.busy || p.removing) return;
  if (id === p.here) { togglePush(); return; }
  p.removing = id; p.note = null; emit();
  let note: Note;
  try {
    await server.pushRemove({ id });
    note = { kind: "ok", lead: "Removed.", text: "That device gets no more notifications for you." };
  } catch (e) {
    note = { kind: "err", lead: "Not removed.", ...explain(e, "That device still gets your notifications.") };
  }
  await reloadPush(note);
}

// ---------------------------------------------------------------- wiring: what the browser tells the app

export function wire(): void {
  // a held key must not press a button again and again; Escape closes what is open, innermost first: a confirmation,
  // the shorter times, then the view itself
  document.addEventListener("keydown", (ev) => {
    const t = ev.target as HTMLElement;
    if (ev.repeat && (ev.key === "Enter" || ev.key === " ") && t.closest?.("button, summary, a")) ev.preventDefault();
    if (ev.key !== "Escape" || S.legend) return;
    const box = t.closest?.<HTMLElement>(".slip, #req");
    const id = box?.dataset.id, u = !id ? null : S.links.some((l) => l.id === id) ? lui(id) : ui(id);
    if (box && u && (u.arm || u.edit)) {
      const k = u.arm ? "arm" : "edit";
      u.arm = null; u.edit = false;
      emit();
      box.querySelector<HTMLElement>(`[data-k="${k}"]`)?.focus({ preventScroll: true });
    } else if (S.phase === "app" && parentHash() && !inCeremony()) location.hash = parentHash() as string;
  });
  window.addEventListener("hashchange", route);
  // Back while the signs sheet is open: the sheet closes (its state follows in the dialog's close handler)
  window.addEventListener("popstate", () => { if (S.legend) document.querySelector<HTMLDialogElement>("dialog[open]")?.close(); });
  document.addEventListener("visibilitychange", () => { if (!document.hidden && S.phase === "app") { tick(); refresh(); } });
  window.addEventListener("focus", () => { refresh({ poll: true }); });
  window.addEventListener("online", () => { refresh(); });
  window.addEventListener("offline", () => { refresh(); });
  window.addEventListener("pageshow", (ev) => { if (ev.persisted) boot(); });
  setInterval(tick, 1000);
  if ("serviceWorker" in navigator) {
    navigator.serviceWorker.addEventListener("message", (ev) => {
      const d = (ev.data || {}) as { type?: string; request?: unknown };
      if (d.type === "push") refresh();
      if (d.type === "open" && typeof d.request === "string" && /^[\w-]{1,64}$/.test(d.request)) {
        // an access that is already on screen for this request stays where it is: the view follows by itself
        if (shownId() === d.request || location.hash === "#r=" + d.request) refresh();
        else location.hash = "r=" + d.request;
      }
    });
  }
}
