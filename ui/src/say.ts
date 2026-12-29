// The pictures in words. Every diagram is one labelled image: its name is these sentences, in the order of the
// picture, and the same sentences open for everybody behind "Details". Rows of lists get their name here too.
import { askedMore, clean, cutShort, durOfMax, enderOf, linkWord, markMeans, moreTimes, needsMany, orList, pastKey, pastWord, period, riskWords, spanOf, timesWord, whereText } from "./model";
import type { Kind, Link, Req } from "./model";
import { S, entOf, isOpen, linkMarks, linkOf, mineLink, restOf, who } from "./state";
import { agoText, at, clock, dur, durWords, shortDur } from "./time";

const whose = (l: Link | null): string => (!l ? "a link" : mineLink(l) ? "your link" : `${clean(l.created_by)}\u2019s link`);
// what the administrator marked, in words. The app gives no risk level of its own
const risk = (m: string[], none: string): string => (m.length ? `Your administrator marked it: ${m.map((x) => `${clean(x)} ${markMeans(x)}`).join("; ")}.` : none);

/** How an access ended, as sentences: who and when where the server knows. */
export function endText(r: Req): string {
  const key = pastKey(r);
  const by = (p: string | null | undefined) => (p ? who(clean(p)) : "a person");
  const started = r.approval_times[r.approvals.length - 1];
  const ran = r.revoked_at && started ? shortDur(Math.max(0, r.revoked_at - started)) : "";
  return key === "denied" ? (r.denied_reason === "link_revoked" ? `Refused because ${by(r.denied_by)} closed its link. No access was given.` : `By ${by(r.denied_by)}. No access was given.`)
    : key === "revoked" ? `By ${by(r.revoked_by)}${r.revoked_at ? ` at ${at(r.revoked_at)}` : ""}${ran ? `, after ${ran}` : ""}. The agent has lost this access.`
      : key === "revoking" ? `By ${by(r.revoked_by)}. The agent is already cut off. vibegrant is still cleaning up.`
        : key === "expired" ? `At ${at(r.expires as number)}. It ran its full ${dur(spanOf(r))}.`
          : `At ${at(r.created + 3600)}. Nobody decided within 1 hour. No access was given.`;
}
/** Everything the picture of a request says, as sentences in the order of the picture. `sel`: the shorter time chosen, if any. */
export function reqSay(r: Req, kind: Kind, sel: number): string[] {
  const l = linkOf(r.link);
  const m = r.marks || [];
  const got = r.approvals, need = Math.max(r.quorum || 1, got.length), open = need - got.length;
  const rest = restOf(r), others = rest.length ? orList(rest) : "another person";
  const names = got.map((p) => who(clean(p))).join(", ");
  const what = `${clean(r.entitlement)}, ${whereText(r)}`;
  const out = [
    `An agent that has ${whose(l)} asked at ${at(r.created)}.${l && l.max_requests > 1 ? ` Agents used this link ${l.used} of ${l.max_requests} times.` : ""}`,
    kind === "live" ? `It has ${what} until ${at(r.expires as number)}.${askedMore(r) ? ` It asked for ${durWords(askedMore(r))}; ${durWords(r.ttl_seconds)} was approved.` : ""}`
      : kind === "past" ? (!r.expires ? `It asked for ${what}, for ${durWords(askedMore(r) || r.ttl_seconds)}.` : askedMore(r) ? `It asked for ${what}, for ${durWords(askedMore(r))}. A shorter time was approved: ${durWords(r.ttl_seconds)}.` : `It asked for ${what}. Access was approved for ${durWords(r.ttl_seconds)}.`)
        : `It asks for ${what}, for ${durWords(askedMore(r) || r.ttl_seconds)}.${askedMore(r) ? ` Another approver shortened it to ${durWords(r.ttl_seconds)}.` : ""}${sel && sel < r.ttl_seconds ? ` You chose ${durWords(sel)}.` : ""}`,
    `${period(r.description || "This kind of access is no longer in the catalogue")}${r.permissions ? ` Allows: ${period(r.permissions)}` : ""}`,
    risk(m, "Your administrator set no marks on this kind of access."),
  ];
  if (kind === "ask") out.push(`Needs ${need === 1 ? "1 approval" : `${need} approvals`}.${got.length ? ` Approved by ${names}.` : ""}${open > 1 ? ` Open: yours and ${open - 1 === 1 ? "1 more" : `${open - 1} more`}, from ${others}. Access starts after the last approval.` : " Open: yours. Access starts at once when you approve."}`);
  else if (kind === "mine") out.push(`Needs ${need} approvals. Approved by ${names}. Open: ${open === 1 ? "1 approval" : `${open} approvals`}, from ${others}. No access yet.`);
  else if (got.length) out.push(`Approved by ${names}.`);
  if (kind === "live") out.push(`Live. ${r.delivered ? "The agent has fetched its access." : "The agent has not fetched its access yet."}${cutShort(r) ? ` It runs ${dur(spanOf(r))}, not the ${dur(r.ttl_seconds)} approved: OpenBao allows no longer.` : ""}`);
  if (kind === "past") out.push(`${pastWord(r)}. ${endText(r)}${r.expires ? (r.delivered ? " The agent had fetched its access." : " The agent never fetched its access.") : ""}`);
  return out;
}
/** Everything the picture of a link says, as sentences. */
export function linkSay(l: Link): string[] {
  const names = l.entitlements.map(clean).join(", ");
  const left = Math.max(0, l.max_requests - l.used);
  const out = [`${mineLink(l) ? "Your link" : `${clean(l.created_by)}\u2019s link`} for ${names}, made at ${at(l.created)}.`];
  if (isOpen(l)) {
    out.push(l.used ? `Agents asked through it ${timesWord(l.used)}. An agent can ask ${moreTimes(left)}, until ${at(l.expires)}.` : `No agent has used it yet. An agent can ask ${timesWord(left)}, until ${at(l.expires)}. This view changes by itself when one asks.`);
    if (mineLink(l)) out.push(S.issued.has(l.id) ? "Copy the link now and give it to your agent. vibegrant shows it only here, this one time. After you leave this page it cannot be shown again; the link itself keeps working."
      : "The link itself was shown one time and cannot be shown again. It still works for the agent that has it. If your agent does not have it, make a new link and close this one.");
  } else {
    const word = linkWord(l);
    out.push(word === "Closed" ? `Closed${l.revoked_by ? ` by ${who(clean(l.revoked_by))}` : ""}${l.revoked_at ? `, ${at(l.revoked_at)}` : ""}, before its end (${at(l.expires)}).${l.revoked_by ? "" : " Who closed it is not recorded."}` : word === "Used up" ? `Used up: agents asked ${timesWord(l.used)}, as often as it allowed.` : `Expired at ${at(l.expires)}. Agents asked ${timesWord(l.used)} of ${l.max_requests}.`);
  }
  out.push(`Each access can last: ${l.entitlements.map((n) => `${clean(n)} ${durOfMax(entOf(n))}`).join("; ")}.`);
  out.push(risk(linkMarks(l), "Your administrator set no marks on these kinds of access."));
  return out;
}

// ---------------------------------------------------------------- the names of rows

/** Who ended a request and when, where the server knows. `time`: how a time is written (a row has room for the time of day only). */
export function endOf(r: Req, time: (t: number) => string = clock): { p: string | null; when: string } {
  const key = pastKey(r);
  return {
    p: enderOf(r),
    when: key === "revoked" || key === "revoking" ? (r.revoked_at ? time(r.revoked_at) : "") : key === "expired" ? time(r.expires as number) : key === "lapsed" ? time(r.created + 3600) : r.denied_at ? time(r.denied_at) : "",
  };
}
export function rowLabel(r: Req, kind: Kind): string {
  const what = `${clean(r.entitlement)}, ${whereText(r)}`;
  if (kind === "live") return `Live: ${what}, until ${clock(r.expires as number)}, ${riskWords(r.marks)}, ${r.delivered ? "fetched by the agent" : "not fetched yet"}. Open`;
  if (kind === "past") { const { p, when } = endOf(r); return `${pastWord(r)}: ${what}, ${r.expires ? "approved" : "asked"} for ${durWords(r.ttl_seconds)}${p ? `, by ${who(clean(p))}` : ""}${when ? `, ${when}` : `, asked ${agoText(r.created)}`}. Open`; }
  const got = r.approvals.length, need = Math.max(r.quorum || 1, got);
  const l = linkOf(r.link), rest = kind === "mine" ? restOf(r) : [];
  return `${what}, for ${durWords(r.ttl_seconds)}, ${riskWords(r.marks)}${needsMany(r) ? `, ${got} of ${need} approvals` : ""}${kind === "mine" ? `, you approved${rest.length ? `, waiting for ${orList(rest)}` : ""}` : ""}${l ? (mineLink(l) ? ", asked through your link" : `, asked through ${clean(l.created_by)}\u2019s link`) : ""}. Open`;
}
export function linkRowLabel(l: Link, open: boolean): string {
  const names = l.entitlements.map(clean).join(", ");
  const own = mineLink(l) ? "your link" : `made by ${clean(l.created_by)}`;
  if (!open) return `${linkWord(l)}: link for ${names}, ${own}, made ${agoText(l.created)}. Open`;
  const left = Math.max(0, l.max_requests - l.used);
  return `Link for ${names}, ${own}, ${l.used ? `an agent can ask ${moreTimes(left)}` : "no agent has asked yet"}, agents can ask until ${clock(l.expires)}, ${riskWords(linkMarks(l))}. Open`;
}
