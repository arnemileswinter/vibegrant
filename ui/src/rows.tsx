// Rows of the lists. Every row is the same picture in small: the name with the signs of its marks, the time with its ring, and
// under them the diagram (whose link, the approvals or the state, the target). Where a sign alone would be guessed it has
// a word or two beside it ("left", "until", "ran 25 min", "3 asks"). The row's accessible name says it all in words.
import { Ago, Icon, Left, Ring } from "./icons";
import { clean, enderOf, isWide, linkWord, nb, orList, pastKey, pastWord, ranOf, riskOf, spanOf } from "./model";
import type { Kind, Link, Req } from "./model";
import { Asks, Avatar, DiagramEl, MarksSmall, Stamp, ageOf, freshAge } from "./parts";
import type { Diagram, Slot } from "./parts";
import { endOf, linkRowLabel, linkSay, reqSay, rowLabel } from "./say";
import { S, isMe, isOpen, kind as kindNow, linkMarks, mineLink, restOf, shownId, ui } from "./state";
import { at, clock, dur, shortDur } from "./time";

function slotsOf(r: Req, kind: Kind): Slot[] {
  const got = r.approvals, need = Math.max(r.quorum || 1, got.length), rest = restOf(r);
  return Array.from({ length: need }, (_, i) => (i < got.length ? { p: got[i] } : { open: true, mine: kind === "ask" && i === got.length, can: rest }));
}
/** How long an ended access ran, in the words of a row: "ran 25 min", or that there was none. */
export function ranText(r: Req): string {
  const ran = ranOf(r);
  return ran === null ? "no access" : `ran ${ran >= spanOf(r) ? dur(spanOf(r)) : ran < 60 ? "< 1\u00a0min" : shortDur(ran)}`;
}
/** The diagram of one request, from its data. `sel`: the shorter time chosen (it is part of what the picture says). */
export function reqDiagram(r: Req, kind: Kind, compact: boolean, sel = 0): Diagram {
  const l = S.links.find((x) => x.id === r.link), u = ui(r.id), past = kind === "past";
  const age = !compact && u.slot ? ageOf(u.slot.at, 600) : null;
  return {
    compact, id: r.id, say: compact ? [] : reqSay(r, kind, sel),
    by: l ? l.created_by : null, used: true, fetched: !!r.delivered && !past,
    access: kind === "live" ? "live" : past ? "cut" : "gate", slots: slotsOf(r, kind), fresh: age !== null && u.slot ? { from: u.slot.from, age } : null,
    cut: past ? pastKey(r) : null, cutBy: past ? enderOf(r) : null, span: past ? ranText(r) : "",
    // one or two words where the picture alone would be guessed: has the agent picked its access up; who else can approve
    agentNote: compact ? "" : kind === "live" ? (r.delivered ? "has access" : "not picked up") : past && r.expires ? (r.delivered ? "had access" : "never used") : "",
    gateNote: compact || past || kind === "live" ? "" : r.approvals.length + 1 < Math.max(r.quorum || 1, r.approvals.length) || kind === "mine" ? (restOf(r).length ? (kind === "ask" ? "you + " : "") + orList(restOf(r)) : "") : "",
    target: { wide: isWide(r), names: isWide(r) ? [] : [r.namespace], idle: past },
  };
}
/** The diagram of a link that no request stands for: the link, an agent that is not there yet, nothing behind it. */
export const linkDiagram = (l: Link, compact: boolean): Diagram => ({
  compact, id: l.id, say: compact ? [] : linkSay(l), short: true,
  by: l.created_by, used: l.used > 0, idle: !l.used, access: "none", slots: [], target: { wide: false, names: [], idle: true },
});

/** One request as a row, a link to its view. `plain`: inside another view (the requests of a link), where it names nothing. */
export function ReqRow({ r, plain }: { r: Req; plain?: boolean }) {
  const kind = kindNow(r), u = ui(r.id);
  const name = <span class={"row-name" + nb(r.entitlement)} id={plain ? undefined : "t-" + r.id} data-x="1">{clean(r.entitlement)}</span>;
  const chev = <Icon name="chev" class="row-chev" />;
  const dg = <DiagramEl m={reqDiagram(r, kind, true)} />;
  if (kind === "past") {
    // an ended access: how it ended, who ended it and when (the sign and its time), and how long it ran
    const { p, when } = endOf(r, plain ? at : clock);
    return (
      <a class="row row-past" href={"#r=" + r.id} aria-label={rowLabel(r, kind)} data-k="row">
        <span class="row-what"><Stamp s={pastKey(r)} word={pastWord(r)} age={freshAge(u, r.status)} pending={!!r._opt} /> {name}</span>
        <span class="row-ago" data-x="1">{p && <Avatar p={p} />}{p && <span class="row-by">{isMe(p) ? "you" : clean(p)}</span>}{when || (plain ? at(r.created) : clock(r.created))}</span>
        <span class="row-dg">{dg}<span class="row-ago">{ranText(r)}</span></span>{chev}
      </a>
    );
  }
  return (
    <a class="row" href={"#r=" + r.id} aria-label={rowLabel(r, kind)} data-k="row">
      <span class="row-what">{name} <MarksSmall marks={r.marks} bare /></span>
      {kind === "live"
        ? <span class="row-time"><Ring until={r.expires as number} total={spanOf(r)} /><Left until={r.expires as number} /><span class="row-unit">left</span></span>
        : <span class="row-time"><Ring /><span data-x="1">{dur(r.ttl_seconds)}</span></span>}
      <span class="row-dg">{dg}{kind !== "live" && <span class="row-ago" data-x="1"><Ago t={r.created} /></span>}</span>
      {kind === "ask" ? <span class="row-go">Decide<Icon name="chev" /></span> : chev}
    </a>
  );
}
/** A link: not a request. The link sign and the kinds it offers, until when, and one speech sign per ask. */
export function LinkRow({ l }: { l: Link }) {
  const open = isOpen(l), names = l.entitlements.map(clean).join(", ");
  const name = <span class="row-name" id={open ? "lt-" + l.id : undefined}><Icon name="link" /><span data-x="1">{names}</span></span>;
  const chev = <Icon name="chev" class="row-chev" />;
  if (!open) {
    return (
      <a class="row row-past row-link" href={"#l=" + l.id} aria-label={linkRowLabel(l, false)} data-k="row">
        <span class="row-what"><Stamp s={linkWord(l) === "Closed" ? "closed" : "expired"} word={linkWord(l)} pending={!!l._opt} /> {name}</span>
        <span class="row-ago" data-x="1">{l.revoked_by && <Avatar p={l.revoked_by} />}{l.revoked_by && <span class="row-by">{isMe(l.revoked_by) ? "you" : clean(l.revoked_by)}</span>}{l.revoked_at ? clock(l.revoked_at) : <Ago t={l.created} />}</span>
        <span class="row-dg"><DiagramEl m={linkDiagram(l, true)} /><Asks l={l} /></span>{chev}
      </a>
    );
  }
  return (
    <a class="row row-link" href={(mineLink(l) ? "#a=" : "#l=") + l.id} aria-label={linkRowLabel(l, true)} data-k="row">
      <span class="row-what">{name} <MarksSmall marks={linkMarks(l)} bare /></span>
      <span class="row-time"><span class="row-unit">until</span><span data-x="1">{clock(l.expires)}</span></span>
      <span class="row-dg"><DiagramEl m={linkDiagram(l, true)} /><Asks l={l} /></span>{chev}
    </a>
  );
}
/** A list of requests, each a slip that opens its view. The one that is open beside the list (wide screens) is marked. */
export function ReqList({ id, items }: { id: string; items: Req[] }) {
  const cur = shownId();
  return (
    <div id={id} class="stack stack-rows">
      {items.map((r) => <article key={r.id} class={"slip" + (cur === r.id ? " is-current" : "")} id={"r-" + r.id} aria-labelledby={"t-" + r.id} data-id={r.id} data-form="row" data-level={kindNow(r) === "past" ? undefined : riskOf(r.marks)}><ReqRow r={r} /></article>)}
    </div>
  );
}
export function LinkList({ id, items }: { id: string; items: Link[] }) {
  const cur = shownId();
  return (
    <div id={id} class="stack stack-rows">
      {items.map((l) => <article key={l.id} class={"slip" + (cur === l.id ? " is-current" : "")} id={"l-" + l.id} data-id={l.id} data-form="row"><LinkRow l={l} /></article>)}
    </div>
  );
}
