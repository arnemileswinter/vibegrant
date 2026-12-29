// One store. Everything the screen shows is a function of `S` (what the server said, where the person is) and of the
// maps below (what the person is doing with one request or link). A change ends with `emit()`, which draws the tree again.
import type { Down, Explained } from "./api";
import { clean, endedAt, kindOf, linkOpen, nameOf, pastWord, linkWord } from "./model";
import type { Entitlement, Health, Kind, Link, LinkSetup, Me, PushDevice, Req, Stage } from "./model";
import { calm, now } from "./time";

export type View = "now" | "request" | "give" | "history" | "settings";
/** What an action said back: a lead in bold, the explanation, and the raw text behind a disclosure. */
export interface Note { kind: "ok" | "err"; lead?: string; text: string; code?: string; raw?: string; ref?: string; gone?: boolean; down?: Down; where?: "minor" | "copy" }
export type Arm = "deny" | "revoke" | "close";
export interface Busy { what: "approve" | Arm; phase?: "prepare" | "passkey" | "send" | "cancelling"; cancelled?: boolean }
/** What just happened, in the place of the decision: a stamp and one sentence. */
export interface Result { kind: string; word: string; text: string; pending?: boolean; at: number }
/** What the person is doing with one request or one link: nothing of this comes from the server. */
export interface Ui {
  ttl?: number; edit?: boolean; arm?: Arm | null; busy?: Busy | null; note?: Note | null; more?: boolean; result?: Result | null;
  kept?: string | null; tip?: string | null; copied?: boolean;
  /** A one-time moment (a stamp pressed on) keeps running when its view is drawn again. */
  fresh?: { what: string; at: number } | null;
  /** Approvals that arrived while the view was open: from which place on, and when. */
  slot?: { from: number; at: number }; seen?: number; had?: boolean;
}
/** An optimistic patch, until the server's answer is on screen. `wait`: until the server stops reporting "approved". */
export interface Patch<T> { patch: Partial<T>; hold?: boolean; seq: number; wait?: boolean }
export interface PushState { state: "checking" | "on" | "off" | "unknown" | "blocked" | "unsupported"; devices?: PushDevice[] | null; here?: string | null; busy?: boolean; removing?: string; note?: Note | null }
export interface Toast { id: number; text: string; err: boolean; go: string; label: string; leaving: boolean }
export interface Lists { need: Req[]; mine: Req[]; live: Req[]; past: Req[]; ready: Link[]; unused: Link[] }
/** Making a link: from which button, and what it waits for. */
export interface Making { from: "home" | "give"; phase: "prepare" | "passkey" | "send" }

export const S = {
  /** boot: nothing known yet; fail: the server did not answer; signin: signed out; app: signed in and loaded. */
  phase: "boot" as "boot" | "fail" | "signin" | "app",
  bootSlow: false, bootFail: null as Explained | null, flash: "",
  me: null as Me | null,
  requests: [] as Req[], links: [] as Link[], loaded: false,
  /** Set when the server's last try to create or remove access was refused by the cluster. */
  minting: null as Health["minting"],
  view: "" as View | "", target: null as string | null, access: null as string | null, linkOnly: false, follow: null as string | null,
  stage: null as { key: string | null; stage: Stage } | null, moved: false,
  from: null as "now" | "history" | null, left: null as string | null, seeking: false, pastAll: false, prefill: null as LinkSetup | null,
  /** How the current view came in: with a short move from the side it came from, or (null) at once. */
  motion: null as { back: boolean } | null,
  seq: 0, applied: 0, stale: null as Explained | null, lastOk: 0, edge: Infinity, linkEdge: Infinity,
  sync: "busy" as "busy" | "done" | "live" | "stale",
  push: { state: "checking" } as PushState,
  /** Link id to link text, for the life of this page only: never written to storage. */
  issued: new Map<string, string>(),
  firstPaint: true, knownAsks: null as Set<string> | null, bumped: false,
  stepsSeen: false, stepsOpen: false,
  keep: null as { person: string; ttl: Map<string, number> } | null, warned: 0,
  making: null as Making | null, makeNote: null as { from: "home" | "give"; note: Note } | null,
  legend: null as { first: boolean } | null,
  say: "", toasts: [] as Toast[],
  lists: { need: [], mine: [], live: [], past: [], ready: [], unused: [] } as Lists,
};
export const U = new Map<string, Ui>();   // per request
export const LU = new Map<string, Ui>();  // per link
export const O = new Map<string, Patch<Req>>();
export const LO = new Map<string, Patch<Link>>();
const slot = (m: Map<string, Ui>, id: string): Ui => { let u = m.get(id); if (!u) { u = {}; m.set(id, u); } return u; };
export const ui = (id: string): Ui => slot(U, id);
export const lui = (id: string): Ui => slot(LU, id);

// ---------------------------------------------------------------- selectors

/** The signed-in person. Views are drawn only while there is one. */
export const me = (): Me => S.me as Me;
export const isMe = (p: string | null | undefined): boolean => !!S.me && p === S.me.person;
export const who = (p: string): string => (isMe(p) ? `${p} (you)` : p);
export const entOf = (name: string): Entitlement | undefined => S.me?.entitlements.find((e) => e.name === name);
export const vm = (r: Req): Req => { const o = O.get(r.id); return o ? { ...r, ...o.patch, _opt: !!o.hold } : r; };
export const linkVm = (l: Link): Link => { const o = LO.get(l.id); return o ? { ...l, ...o.patch, _opt: !!o.hold } : l; };
export const request = (id: string | null): Req | null => { const r = S.requests.find((x) => x.id === id); return r ? vm(r) : null; };
export const linkOf = (id: string | null): Link | null => { const l = S.links.find((x) => x.id === id); return l ? linkVm(l) : null; };
export const kind = (r: Req): Kind => kindOf(r, now());
export const isOpen = (l: Link): boolean => linkOpen(l, now());
export const mineLink = (l: Link | null | undefined): boolean => !!l && isMe(l.created_by);
export const reqsOf = (id: string): Req[] => S.requests.filter((r) => r.link === id).map(vm).sort((a, b) => b.created - a.created);
/** How many waiting requests came through this link: closing it refuses them. */
export const waitingOn = (id: string): number => S.requests.filter((r) => r.link === id && r.status === "pending").length;
/** Who else can give an approval that is still missing: the people who may approve this kind of access, without those who did. */
export const restOf = (r: Req): string[] => r.approvers.filter((p) => !r.approvals.includes(p) && !isMe(p)).map(clean);
export const linkMarks = (l: Link): string[] => [...new Set(l.entitlements.flatMap((n) => entOf(n)?.marks || []))];
/** On a wide screen there is room: the details of an access are open until the person closes them. */
export const isWide = (): boolean => (document.getElementById("shell")?.clientWidth || 0) >= 896;
export const moreOpen = (u: Ui): boolean => (u.more === undefined ? isWide() : u.more);
export const chosen = (r: Req, u: Ui): number => (u.ttl && u.ttl < r.ttl_seconds ? u.ttl : r.ttl_seconds);

export interface Access { l: Link; reqs: Req[]; cur: Req | null }
/**
 * One access has one view that moves through stages in place: link ready, the agent asked (the decision), waiting for
 * others, live, ended. A waiting request takes the view. An open link is itself: it waits for the next request and
 * lists what came. A link that is over and took one request is that request; one that took none or several lists them.
 */
export function accessOf(l: Link): Access {
  const reqs = reqsOf(l.id);
  const by = (k: Kind) => reqs.find((r) => kind(r) === k);
  return { l, reqs, cur: by("ask") || by("mine") || (!isOpen(l) && reqs.length === 1 ? reqs[0]! : null) };
}
export interface Shown { a: Access | null; l: Link | null; r: Req | null; stage: Stage; key: string }
/** What the access view shows: the request named in the address, or the foremost request of the access named there, or its link alone. */
export function shown(): Shown | null {
  if (S.access) {
    const l = linkOf(S.access);
    if (!l) return null;
    const a = accessOf(l), rest: Stage = isOpen(l) ? "ready" : "ended";
    if (S.linkOnly) return { a, l, r: null, stage: rest, key: l.id };
    // the view stays with the request it has been showing (asked, live, ended), unless a new one waits for a decision
    const f = S.follow ? a.reqs.find((q) => q.id === S.follow) : null;
    const r = f && !(a.cur && kind(a.cur) === "ask" && kind(f) !== "ask") ? f : a.cur;
    return { a, l, r, stage: r ? kind(r) : rest, key: r ? r.id : l.id };
  }
  const r = request(S.target);
  return r ? { a: null, l: linkOf(r.link), r, stage: kind(r), key: r.id } : null;
}
export const shownId = (): string | null => (S.view === "request" ? shown()?.key ?? null : null);
/** The list an access belongs to: where "back" leads, and what is shown beside it on a wide screen. */
export function homeOf(x: Shown | null): "now" | "history" {
  if (S.from) return S.from;
  // right after my own decision the way back is Home, the same as "Done"; an access that had ended before lives in History
  if (x?.r && ui(x.r.id).result) return "now";
  return x && (x.stage === "past" || x.stage === "ended") ? "history" : "now";
}
/** On a wide screen the list stays beside the access: the list selects, the view decides. */
export const sideView = (): "now" | "history" | null => (S.view === "request" ? homeOf(shown()) : null);
/** On a wide screen the agent sits next to this window and the passkey may be on the phone: either device can decide. */
export function handover(): string {
  const p = S.push;
  if ((p.devices || []).some((d) => d.id !== p.here)) return "Approve here, or from the notification on your other device. This view follows by itself.";
  return isWide() ? "Approve here, or open vibegrant on your phone. This view follows by itself." : "";
}

// ---------------------------------------------------------------- messages

let toastId = 0;
const dropToast = (t: Toast): void => { S.toasts = S.toasts.filter((x) => x !== t); emit(); };
/** Takes a message away: it falls, then it is gone. */
export function leaveToast(t: Toast): void {
  if (!S.toasts.includes(t) || t.leaving) return;
  if (calm()) { dropToast(t); return; }
  t.leaving = true;
  emit();
  setTimeout(() => dropToast(t), 400);
}
/** A passing message. `err`: it stays 12 s and has an OK button. `go`: it carries a link to what it is about. */
export function toast(text: string, { err = false, ms = 0, go = "", label = "" } = {}): void {
  const t: Toast = { id: ++toastId, text, err, go, label, leaving: false };
  const same = S.toasts.filter((x) => x.err === err);
  S.toasts = [...S.toasts.filter((x) => x.err !== err || same.indexOf(x) >= same.length - 1), t]; // at most two of a kind
  setTimeout(() => leaveToast(t), ms || (err ? 12000 : 4000));
}
let sayTimer = 0;
/** For screen readers only: something changed by itself. The line is cleared after 6 s. */
export function say(text: string): void {
  S.say = text;
  clearTimeout(sayTimer);
  sayTimer = window.setTimeout(() => { S.say = ""; emit(); }, 6000);
}

// ---------------------------------------------------------------- from data to what the views show

const STAGE_SAYS: Partial<Record<Stage, string>> = {
  ask: "Your agent asked. Decide here.",
  mine: "Your approval is recorded. It waits for one more person.",
  live: "Approved. The access is live now.",
  past: "This access has ended.", ended: "This link has ended.",
};
/** The heading of the access view: its stage in words (a screen reader reads it when the view opens). */
export function stageTitle(x: Shown): string {
  const { r, l, stage } = x;
  const names = r ? nameOf(r) : l!.entitlements.map(clean).join(", ");
  const word = stage === "ask" ? "Decide" : stage === "mine" ? "Waiting for others" : stage === "live" ? "Live" : stage === "ready" ? "Link, waiting for an agent" : r ? pastWord(r) : `Link, ${linkWord(l!).toLowerCase()}`;
  return `${word}: ${names}`;
}
const TITLE: Record<View, string> = { now: "Home", request: "Access", give: "Give an agent access", history: "History", settings: "Settings" };
export const titleOf = (v: View): string => TITLE[v];

/** Sorts the requests and links into the lists of Home and History, and notes when the next one runs out. */
function sortLists(): void {
  const L: Lists = { need: [], mine: [], live: [], past: [], ready: [], unused: [] };
  let edge = Infinity, linkEdge = Infinity;
  for (const r of S.requests.map(vm)) {
    const k = kind(r);
    if (k === "live") { L.live.push(r); edge = Math.min(edge, r.expires as number); }
    else L[k === "past" ? "past" : k === "mine" ? "mine" : "need"].push(r);
  }
  for (const l of S.links.map(linkVm)) {
    if (isOpen(l)) { L.ready.push(l); linkEdge = Math.min(linkEdge, l.expires); }
    else if (mineLink(l) && !S.requests.some((r) => r.link === l.id)) L.unused.push(l);
  }
  // every list has one order that a person can predict: what waits longest first (it lapses first), what ends soonest
  // first, and in History the newest end first
  L.need.sort((a, b) => a.created - b.created); L.mine.sort((a, b) => a.created - b.created);
  L.live.sort((a, b) => (a.expires as number) - (b.expires as number));
  L.past.sort((a, b) => endedAt(b) - endedAt(a));
  L.ready.sort((a, b) => a.expires - b.expires); L.unused.sort((a, b) => b.created - a.created);
  // a request that arrives while I am on another view: say so on that view, with a way to open it. On a decision or in
  // set-up the line beside the back link says it; Home lists it.
  const known = S.knownAsks || new Set<string>();
  for (const r of L.need) {
    if (known.has(r.id) || S.firstPaint || (S.view !== "history" && S.view !== "settings")) continue;
    toast(`${mineLink(linkOf(r.link)) ? "Your agent" : "An agent"} asks for ${nameOf(r)}. It needs you.`, { ms: 20000, go: "#r=" + r.id, label: "Open" });
  }
  if (S.knownAsks && S.knownAsks.size !== L.need.length && !S.firstPaint) S.bumped = true;
  S.knownAsks = new Set(L.need.map((r) => r.id));
  S.lists = L; S.edge = edge; S.linkEdge = linkEdge;
}
/** Follows the open access through its stages, and says in words what changed by itself (another person approved, the agent fetched). */
function followAccess(): void {
  S.moved = false;
  if (S.view !== "request") return;
  const x = shown();
  if (!x) { if (!S.seeking) S.stage = null; return; }
  const { r, l, stage } = x;
  if (S.access) S.follow = r ? r.id : null;
  const u = r ? ui(r.id) : lui(l!.id);
  if (r) {
    const got = r.approvals.length, need = Math.max(r.quorum || 1, got);
    let heard = "";
    if (u.seen !== undefined && got > u.seen) {
      u.slot = { from: u.seen, at: performance.now() };
      const p = r.approvals[got - 1]!;
      if (!isMe(p)) heard = `${clean(p)} approved. ${got} of ${need} approved.`;
    }
    if (u.had === false && r.delivered) heard = "The agent has fetched its access.";
    u.seen = got; u.had = !!r.delivered;
    if (heard && !u.busy) say(heard);
  }
  const was = S.stage;
  S.stage = { key: S.access || S.target, stage };
  // the access moved on by itself (the agent asked, another person approved, it ended): the view itself is the message; a
  // screen reader hears it in words
  if (was && was.key === S.stage.key && was.stage !== stage && !(r && u.result) && !u.busy) {
    say(stage === "ask" && !mineLink(l) ? "An agent asked. Decide here." : STAGE_SAYS[stage] || "");
    S.moved = true;
  }
}

let draw: () => void = () => {};
let drawing = false, again = false;
/** Who draws the tree. */
export function onChange(fn: () => void): void { draw = fn; }
/** Something changed: work out what the views show, and draw. The tree is drawn before this returns. */
export function emit(): void {
  if (drawing) { again = true; return; }
  drawing = true;
  try {
    do {
      again = false;
      if (S.phase === "app" && S.loaded) { sortLists(); followAccess(); }
      const n = S.lists.need.length;
      document.title = S.phase === "app" && S.view ? `${n ? `(${n}) ` : ""}vibegrant: ${TITLE[S.view]}` : "vibegrant";
      draw();
    } while (again);
  } finally { drawing = false; }
}
