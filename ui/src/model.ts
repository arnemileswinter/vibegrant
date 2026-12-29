// What the server sends, as types, and what the app derives from it without looking at the screen.
import { dur, parseDur } from "./time";

export interface Entitlement {
  name: string; description: string; permissions: string; cluster_wide: boolean; namespaces: string[];
  /** humantime text, for example "8h". */
  max_ttl: string; marks: string[]; quorum: number;
}
export interface Me { person: string; entitlements: Entitlement[]; vapid: string }
export type Status = "pending" | "approved" | "denied" | "expired" | "revoking" | "revoked";
/** One entry of GET requests. The catalogue fields are null when the kind of access has left the catalogue. */
export interface Req {
  id: string; link: string; status: Status; created: number; entitlement: string;
  description: string | null; permissions: string | null; marks: string[] | null; cluster_wide: boolean | null;
  namespace: string; ttl_seconds: number; reason: string; key_fingerprint: string;
  approvals: string[]; approval_times: number[]; quorum: number | null; approvers: string[]; approved_by_me: boolean;
  expires: number | null; delivered: boolean; service_account: string | null;
  denied_by: string | null; denied_reason?: string | null; denied_at?: number | null; revoked_by?: string | null; revoked_at?: number | null;
  /** How long the agent asked for, where the server keeps it: an approver can shorten `ttl_seconds`. */
  asked_ttl_seconds?: number | null;
  /** Set by the app: an optimistic patch is on it and the server has not answered yet. */
  _opt?: boolean;
}
/** One entry of GET links. */
export interface Link {
  id: string; created_by: string; created: number; expires: number; entitlements: string[];
  max_requests: number; used: number; usable: boolean; revoked: boolean;
  /** Who closed the link and when, where the server keeps it. */
  revoked_by?: string | null; revoked_at?: number | null;
  _opt?: boolean; _closed?: boolean;
}
/** GET health. `minting`: set when the last try to create or remove access was refused by the cluster, with the times (seconds) of the first and the last such try. Nothing has been tried since. */
export interface Health { minting: { failing_since: number; last_failed: number } | null }
export interface PushDevice { id: string; service: string | null; added: number }
/** A WebAuthn step that the server started: its handle and the options for the browser, with binary fields as base64url. */
export interface Ceremony<Options> { ceremony: string; options: { publicKey: Options } }
export interface Grant { request: string; entitlement: string; namespace: string; ttl_secs: number; key_fingerprint: string }
export interface LinkSetup { entitlements: string[]; max_requests: number; valid: string }

/** Where a request is for the person who looks at it: to decide, approved by me and waiting, live, or over. */
export type Kind = "ask" | "mine" | "live" | "past";
/** The stage of the access view: a request's kind, or a link that waits ("ready") or is over ("ended"). */
export type Stage = Kind | "ready" | "ended";
export type Risk = "none" | "raised" | "high";
export type PastKey = "denied" | "revoked" | "revoking" | "expired" | "lapsed";

/** Text from an agent: control and direction-override characters become a visible mark, so they cannot hide or reorder anything. */
export const clean = (s: unknown): string => String(s ?? "")
  .replace(/[\t\n\r]+/g, " ")
  .replace(/[\u0000-\u001f\u007f-\u009f\u00ad\u061c\u180e\u200b-\u200f\u2028-\u202e\u2060-\u206f\ufeff\ufff9-\ufffb]/g, "\ufffd");

export const HIGH = ["admin", "secrets", "node"];
export const MARKS: Record<string, string> = {
  admin: "full rights, can change who may do what",
  secrets: "reads passwords and keys",
  node: "reaches the servers themselves",
  exec: "runs commands inside running apps",
  writes: "changes and deletes things",
};
/** The same marks in two plain words, for the sign itself: a person who does not know Kubernetes reads these. */
export const MARK_SHORT: Record<string, string> = { admin: "full rights", secrets: "reads secrets", node: "reaches servers", exec: "runs commands", writes: "changes things" };
export const markShort = (x: string): string => MARK_SHORT[x] || clean(x);
export const markMeans = (x: string): string => MARKS[x] || "a risk that your administrator marked";
/** Not shown as a level. It orders the kinds (the dangerous ones last), keeps them out of the one-press link, and
 *  puts the red surface on an access that has one of the HIGH marks. */
export const riskOf = (marks: string[] | null | undefined): Risk => { const m = marks || []; return m.some((x) => HIGH.includes(x)) ? "high" : m.length ? "raised" : "none"; };
export const riskWords = (marks: string[] | null | undefined): string => { const m = marks || []; return !m.length ? "no marks" : `marked ${m.join(", ")}`; };
/** The least risky kind first: no list opens with full control of the cluster. */
export const kindRank = (e: Entitlement | undefined): number => (!e ? 9 : { none: 0, raised: 1, high: 2 }[riskOf(e.marks)] * 10 + e.marks.length);
/** The longest time one access of this kind can last, in seconds; 0 when the catalogue's text cannot be read. */
export const parseMax = (e: Entitlement): number => parseDur(e.max_ttl);
/** "up to 2 h", in the words of the access picture. */
export const durOfMax = (e: Entitlement | undefined): string => { const max = e ? parseMax(e) : 0; return max ? `up to ${dur(max)}` : "as your administrator set"; };
export const isHighKind = (e: Entitlement): boolean => riskOf(e.marks) === "high" || (e.quorum || 1) > 1;

export function kindOf(r: Req, t: number): Kind {
  if (r.status === "pending") return r.approved_by_me ? "mine" : "ask";
  if (r.status === "approved") return r.expires && r.expires <= t ? "past" : "live";
  return "past"; // denied, expired, revoked, and revoking (the agent is already cut off)
}
/** How long the access really runs: the server ends it with OpenBao's lease, which can be shorter than what was approved. */
export function spanOf(r: Req): number {
  const t = r.approval_times[r.approvals.length - 1];
  if (!r.expires || !t) return r.ttl_seconds;
  return Math.max(1, Math.min(r.ttl_seconds, r.expires - t));
}
/** The time the agent asked for, when an approver made it shorter; else 0. */
export const askedMore = (r: Req): number => (r.asked_ttl_seconds && r.asked_ttl_seconds > r.ttl_seconds ? r.asked_ttl_seconds : 0);
/** How long an access that has ended really ran, in seconds; null when none was given. */
export function ranOf(r: Req): number | null {
  const start = r.approval_times[r.approvals.length - 1];
  if (!r.expires || !start) return null;
  const end = (r.status === "revoked" || r.status === "revoking") && r.revoked_at ? Math.min(r.revoked_at, r.expires) : r.expires;
  return Math.max(0, end - start);
}
/** When a request reached its end (for the order of History): stopped, ran out, lapsed, or (the time is not kept) asked. */
export function endedAt(r: Req): number {
  if ((r.status === "revoked" || r.status === "revoking") && r.revoked_at) return r.revoked_at;
  if (r.status === "approved" && r.expires) return r.expires;
  if (r.status === "expired") return r.expires || r.created + 3600;
  if (r.status === "denied" && r.denied_at) return r.denied_at;
  return r.created;
}
export const cutShort = (r: Req): boolean => !!r.expires && r.status !== "pending" && spanOf(r) < r.ttl_seconds - 30;
/** The server grants whole seconds and at least 10 minutes: no shorter choice is offered. */
const LADDER = [600, 900, 1800, 3600, 7200, 14400, 28800, 43200, 86400];
export const presets = (asked: number): number[] => [...LADDER.filter((x) => x < asked).slice(-3), asked];
export const isWide = (r: Req): boolean => r.cluster_wide === true || (r.cluster_wide !== false && !r.namespace);
export const whereText = (r: Req): string => (isWide(r) ? "whole cluster" : `namespace ${clean(r.namespace)}`);
export const nameOf = (r: Req): string => `${clean(r.entitlement)}, ${whereText(r)}`;
export const needsMany = (r: Req): boolean => (r.quorum || 1) > 1;
/** How a request ended, as a key (for the sign) and as the word people read. "Stop" is the action, "Stopped" its result. */
export function pastKey(r: Req): PastKey {
  if (r.status === "denied" || r.status === "revoked" || r.status === "revoking") return r.status;
  return r.expires ? "expired" : "lapsed";
}
const PAST_WORD: Record<PastKey, string> = { denied: "Denied", revoked: "Stopped", revoking: "Stopping", expired: "Expired", lapsed: "Lapsed" };
export const pastWord = (r: Req): string => PAST_WORD[pastKey(r)];
/** Who ended it, where the server knows: who denied, who stopped. */
export const enderOf = (r: Req): string | null => (r.status === "denied" ? r.denied_by : r.status === "revoked" || r.status === "revoking" ? r.revoked_by : null) || null;

export const linkOpen = (l: Link, t: number): boolean => l.usable && l.expires > t;
export const linkWord = (l: Link): "Closed" | "Used up" | "Expired" => (l._closed || l.revoked ? "Closed" : l.used >= l.max_requests ? "Used up" : "Expired");
/** The settings a link was made with, to make one like it again. */
export function settingsOf(l: Link): LinkSetup {
  const span = l.expires - l.created;
  const valid = ([["15m", 900], ["1h", 3600], ["8h", 28800]] as const).reduce((best, v) => (Math.abs(v[1] - span) < Math.abs(best[1] - span) ? v : best))[0];
  return { entitlements: l.entitlements.slice(), max_requests: l.max_requests, valid };
}

export const orList = (names: string[]): string => (names.length <= 1 ? names.join("") : names.length > 4 ? `${names.slice(0, 3).join(", ")} or ${names.length - 3} others` : `${names.slice(0, -1).join(", ")} or ${names[names.length - 1]}`);
export const timesWord = (n: number): string => (n === 1 ? "1 time" : `${n} times`);
export const moreTimes = (n: number): string => (n === 1 ? "1 more time" : `${n} more times`);
export const initialOf = (p: string | null | undefined): string => clean(p || "?").slice(0, 1).toUpperCase();
export const period = (t: string): string => { const s = clean(t).trim(); return /[.!?]$/.test(s) ? s : s + "."; };
/** A short name is never broken inside ("cluster-admin" stays whole); a very long one may wrap. */
export const nb = (t: string): string => (String(t || "").length <= 22 ? " nb" : "");
/** The start of the key's fingerprint, for the head of a request: short enough to compare by eye with what the agent printed. */
export const keyShort = (fp: string): string => keyText(clean(fp || "").slice(0, 16));
export function keyText(fp: string): string {
  const s = clean(fp || "");
  return /^[0-9a-f]+$/i.test(s) ? s.replace(/(.{4})(?=.)/g, "$1 ") : s;
}
