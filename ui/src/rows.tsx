// Rows of the lists. Every row is the same picture in small: the name with its risk meter, the time with its ring, and
// under them the diagram (whose link, the approvals or the state, the target). The row's accessible name says it in words.
import { Ago, Icon, Left, Ring } from "./icons";
import { clean, enderOf, isWide, linkWord, nb, pastKey, pastWord, spanOf } from "./model";
import type { Kind, Link, Req } from "./model";
import { DiagramEl, Avatar, Meter, OfferSigns, Sr, Stamp, ageOf, freshAge } from "./parts";
import type { Diagram, Slot } from "./parts";
import { endOf, linkRowLabel, linkSay, reqSay, rowLabel } from "./say";
import { S, isOpen, kind as kindNow, linkMarks, mineLink, restOf, shownId, ui } from "./state";
import { clock, dur } from "./time";

function slotsOf(r: Req, kind: Kind): Slot[] {
  const got = r.approvals, need = Math.max(r.quorum || 1, got.length), rest = restOf(r);
  return Array.from({ length: need }, (_, i) => (i < got.length ? { p: got[i] } : { open: true, mine: kind === "ask" && i === got.length, can: rest }));
}
/** The diagram of one request, from its data. `sel`: the shorter time chosen (it is part of what the picture says). */
export function reqDiagram(r: Req, kind: Kind, compact: boolean, sel = 0): Diagram {
  const l = S.links.find((x) => x.id === r.link), u = ui(r.id), past = kind === "past";
  const age = !compact && u.slot ? ageOf(u.slot.at, 600) : null;
  return {
    compact, id: r.id, say: compact ? [] : reqSay(r, kind, sel),
    by: l ? l.created_by : null, used: true, fetched: !!r.delivered,
    access: kind === "live" ? "live" : past ? "cut" : "gate", slots: slotsOf(r, kind), fresh: age !== null && u.slot ? { from: u.slot.from, age } : null,
    cut: past ? pastKey(r) : null, cutBy: past ? enderOf(r) : null, span: past ? dur(r.expires ? spanOf(r) : r.ttl_seconds) : "",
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
    // an ended access: how it ended, and when and by whom where the server knows
    const { p, when } = endOf(r);
    return (
      <a class="row row-past" href={"#r=" + r.id} aria-label={rowLabel(r, kind)} data-k="row">
        <span class="row-what"><Stamp s={pastKey(r)} word={pastWord(r)} age={freshAge(u, r.status)} pending={!!r._opt} /> {name}</span>
        <span class="row-ago" data-x="1">{p && <Avatar p={p} />}{when || <Ago t={r.created} />}</span>
        <span class="row-dg">{dg}</span>{chev}
      </a>
    );
  }
  return (
    <a class="row" href={"#r=" + r.id} aria-label={rowLabel(r, kind)} data-k="row">
      <span class="row-what">{name} <Meter marks={r.marks} /></span>
      {kind === "live"
        ? <span class="row-time"><Ring until={r.expires as number} total={spanOf(r)} /><Left until={r.expires as number} /></span>
        : <span class="row-time"><Ring /><span data-x="1">{dur(r.ttl_seconds)}</span></span>}
      <span class="row-dg">{dg}{kind !== "live" && <span class="row-ago" data-x="1"><Ago t={r.created} /></span>}</span>{chev}
    </a>
  );
}
/** A link: not a request. The link sign and what it is for; the diagram ends at an agent that is not there yet. */
export function LinkRow({ l }: { l: Link }) {
  const open = isOpen(l), names = l.entitlements.map(clean).join(", ");
  const name = <span class="row-name" id={open ? "lt-" + l.id : undefined}><Icon name="link" />Link<Sr>{` for ${names}`}</Sr></span>;
  const chev = <Icon name="chev" class="row-chev" />;
  if (!open) {
    return (
      <a class="row row-past row-link" href={"#l=" + l.id} aria-label={linkRowLabel(l, false)} data-k="row">
        <span class="row-what"><Stamp s={linkWord(l) === "Closed" ? "closed" : "expired"} word={linkWord(l)} pending={!!l._opt} /> {name} <OfferSigns l={l} /></span>
        <span class="row-ago" data-x="1"><Ago t={l.created} /></span>{chev}
      </a>
    );
  }
  return (
    <a class="row row-link" href={(mineLink(l) ? "#a=" : "#l=") + l.id} aria-label={linkRowLabel(l, true)} data-k="row">
      <span class="row-what">{name} <OfferSigns l={l} /> <Meter marks={linkMarks(l)} /></span>
      <span class="row-time closes"><Icon name="closes" /><span data-x="1">{clock(l.expires)}</span></span>
      <span class="row-dg"><DiagramEl m={linkDiagram(l, true)} /></span>{chev}
    </a>
  );
}
/** A list of requests, each a slip that opens its view. The one that is open beside the list (wide screens) is marked. */
export function ReqList({ id, items }: { id: string; items: Req[] }) {
  const cur = shownId();
  return (
    <div id={id} class="stack stack-rows">
      {items.map((r) => <article key={r.id} class={"slip" + (cur === r.id ? " is-current" : "")} id={"r-" + r.id} aria-labelledby={"t-" + r.id} data-id={r.id} data-form="row"><ReqRow r={r} /></article>)}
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
