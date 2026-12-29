// The pieces every view is made of: the access diagram (person, link, agent, approvals, target), the risk meter, the
// marks, stamps, notes and buttons. Signs first, words where signs do not speak.
import type { ComponentChildren } from "preact";
import { useLayoutEffect, useRef } from "preact/hooks";
import { Icon, Ring, markIcon } from "./icons";
import type { IconName } from "./icons";
import { HIGH, MARKS, clean, initialOf, markMeans, parseMax, riskOf } from "./model";
import type { Entitlement, Link } from "./model";
import { entOf, isMe, me } from "./state";
import type { Arm, Note, Ui } from "./state";
import { dur } from "./time";

/** Text for screen readers only. */
export const Sr = ({ children }: { children: ComponentChildren }) => <span class="vh">{children}</span>;

type BtnProps = { class?: string; off?: boolean | null; busy?: boolean | null; onClick?: (e: MouseEvent) => void; children?: ComponentChildren; [attr: `data-${string}` | `aria-${string}`]: string | undefined; id?: string; hidden?: boolean };
/** A button. One that is not available right now (`off`: a second press on a pressed button, a button behind an open question) stays in place and does nothing. */
export function Btn({ class: cls, off, busy, onClick, children, ...rest }: BtnProps) {
  return (
    <button type="button" class={"btn" + (cls ? " " + cls : "")} aria-busy={busy ? "true" : undefined} aria-disabled={off ? "true" : undefined}
      onClick={(e) => { if (!off && onClick) onClick(e); }} {...rest}>{children}</button>
  );
}

/**
 * A one-time moment (a stamp pressed on, an approval place filling) keeps running when the element is made again: it
 * starts `age` ms into its animation. The age counts when the element is made; drawing it again does not move it.
 */
function useAged(cls: string, age: number | null | undefined): { class: string; style?: Record<string, string> } {
  const first = useRef(age);
  if (age === null || age === undefined) { first.current = null; return { class: cls }; }
  if (first.current === null || first.current === undefined) first.current = age;
  return { class: cls + " is-fresh", style: first.current > 20 ? { "--age": `-${Math.round(first.current)}ms` } : undefined };
}
export const ageOf = (at: number, max: number): number | null => { const age = performance.now() - at; return age < max ? age : null; };
export const freshAge = (u: Ui, what: string): number | null => (u.fresh && u.fresh.what === what ? ageOf(u.fresh.at, 700) : null);

const STATE_ICON: Record<string, IconName> = { approved: "check", denied: "x", revoked: "revoke", revoking: "revoke", expired: "clock", lapsed: "wait", closed: "revoke", used: "check" };
/** The result of an action or the end of an access, as a tag: a sign and one word. */
export function Stamp({ s, word, age, pending }: { s: string; word: string; age?: number | null; pending?: boolean }) {
  return <span {...useAged("stamp" + (pending ? " stamp-pending" : ""), age)} data-s={s}><Icon name={STATE_ICON[s] || "clock"} />{word}</span>;
}
export const END_ICON: Record<string, IconName> = { ...STATE_ICON, closed: "x" };
/** How something ended, large: the loudest thing on an ended view. */
export function EndWord({ s, word, age }: { s: string; word: string; age: number | null }) {
  return <p {...useAged("stamp end-word", age)} data-s={s}><Icon name={END_ICON[s] || "clock"} />{word}</p>;
}
/** A sign that pops in when it is new (the check on "Copied"). */
export function FreshIcon({ name, age }: { name: IconName; age: number | null }) {
  const a = useAged("", age);
  return <Icon name={name} class={a.class.trim()} style={a.style} />;
}

/** Fills a note line: a lead in bold, the explanation, and the raw text behind a disclosure. */
export function NoteBox({ id, class: cls = "note", role = "status", note, children }: { id?: string; class?: string; role?: "status" | "alert"; note?: Note | null; children?: ComponentChildren }) {
  return (
    <div id={id} class={cls + (note ? (note.kind === "ok" ? " is-ok" : " is-err") + " is-new" : "")} role={role}>
      {note ? [
        <p>{note.lead && <strong>{note.lead} </strong>}{note.text}</p>,
        note.ref && <p class="ref">Reference for your administrator: <span class="word">{note.ref}</span></p>,
        note.raw && <details class="raw"><summary>Technical detail</summary><code>{note.code ? `${note.code}: ${note.raw}` : note.raw}</code></details>,
      ] : children}
    </div>
  );
}
export const FailLine = ({ note }: { note?: Note | null }) => (note && note.where === "minor" ? <p class="fail-line" role="alert"><strong>{note.lead} </strong>{note.text}</p> : null);

/**
 * The focus never stays on nothing. When a part of the page (the element with id `box`) changes under the focus and the
 * control it was on is gone, the focus goes to the control with the same role (`data-k`) in the new content, else to
 * `fallback` (the heading that says what is on screen now).
 */
export function useFocusKept(box: string, fallback: string | null): void {
  const active = document.activeElement as HTMLElement | null;
  const held = useRef<string | null | undefined>(undefined);
  held.current = active && document.getElementById(box)?.contains(active) ? active.closest<HTMLElement>("[data-k]")?.dataset.k || null : undefined;
  useLayoutEffect(() => {
    const k = held.current, now = document.getElementById(box);
    if (k === undefined || !now || now.contains(document.activeElement)) return;
    const same = k ? now.querySelector<HTMLElement>(`[data-k="${k}"]`) : null;
    (same || (fallback ? document.querySelector<HTMLElement>(fallback) : null))?.focus({ preventScroll: true });
  });
}

// ---------------------------------------------------------------- two steps in place

export interface ArmLabels { ask: string; icon: IconName | ""; q: string; keep: string; yes: string }
/**
 * Two steps, and nothing moves: the pressed button stays where it is (and does nothing on a second press); the question
 * opens above it with the safe answer first. The keyboard focus goes to the safe answer, so a double tap and a double
 * Enter both end without harm, and the view says in words what was not done.
 */
export function ArmBtn({ u, what, labels, onArm }: { u: Ui; what: Arm; labels: ArmLabels; onArm: () => void }) {
  const open = u.arm === what;
  return <Btn key="arm" aria-expanded={open ? "true" : "false"} off={open} onClick={onArm} data-act="arm" data-arm={what} data-k="arm">{labels.icon && <Icon name={labels.icon} />}{labels.ask}</Btn>;
}
export function ConfirmBox({ u, what, labels, onKeep, onYes }: { u: Ui; what: Arm; labels: ArmLabels; onKeep: () => void; onYes: () => void }) {
  if (u.arm !== what) return null;
  return (
    <div class="confirm-box" role="group" aria-label={labels.q}>
      <p class="confirm-q">{labels.q}</p>
      <div class="confirm-go">
        <Btn onClick={onKeep} data-act="keep" data-k="keep">{labels.keep}</Btn>
        <Btn class="confirm" onClick={onYes} data-act={what} data-k="yes">{labels.yes}</Btn>
      </div>
    </div>
  );
}

// ---------------------------------------------------------------- risk

/** Risk as a meter of three steps (the shape says the level, the colour repeats it) and the level in words. */
export function Meter({ marks, bare }: { marks: string[] | null | undefined; bare?: boolean }) {
  const level = riskOf(marks), n = level === "high" ? 3 : level === "raised" ? 2 : 0;
  return (
    <span class="meter" data-level={level}>
      <span class="meter-bars" aria-hidden="true">{[1, 2, 3].map((i) => <i class={i <= n ? "is-on" : undefined} />)}</span>
      {!bare && <span class="meter-w">{level === "high" ? "High risk" : level === "raised" ? "Medium risk" : "No risk marked"}</span>}
    </span>
  );
}
/** Every mark this app knows, with what it means and its sign (for the legend). */
export const MARK_WORDS: [string, string, IconName][] = Object.entries(MARKS).map(([x, means]) => [x, means, markIcon(x)]);
/** What the access permits: one pictogram per mark with its one word. A press shows what it means. */
export function MarksBig({ marks, u, onTip }: { marks: string[] | null; u: Ui; onTip: (mark: string) => void }) {
  const m = marks || [];
  if (!m.length) return null;
  const open = u.tip && m.includes(u.tip) ? u.tip : null;
  return (
    <>
      <ul class="marks marks-big" aria-label="What it can do">
        {m.map((x) => (
          <li class={HIGH.includes(x) ? "hi" : undefined}>
            <button type="button" class="mark-btn" aria-expanded={open === x ? "true" : "false"} aria-label={`${clean(x)}: ${markMeans(x)}`} onClick={() => onTip(x)}
              data-act="tip" data-mark={x} data-k={"tip-" + clean(x)}><Icon name={markIcon(x)} /><b data-x="1">{clean(x)}</b></button>
          </li>
        ))}
      </ul>
      {open && <p class="tip" role="status"><b data-x="1">{clean(open)}</b> {markMeans(open)}</p>}
    </>
  );
}

// ---------------------------------------------------------------- the access diagram: person, link, agent, approvals, target
//
// One picture language for every view and every row. Left to right: who made the link (a circle with the initial; mine
// is filled), the agent (a robot), the target (the cluster as a grid: all cells lit for the whole cluster, one cell lit
// and named for one namespace). The two connections carry the state. Person to agent is the link: dashed until an agent
// has used it, then solid. Agent to target is the access: a gate with one place per approval while it is undecided, a
// moving pulse while it is live, a cut when it was denied, stopped or ran out. A check on the robot: the agent has
// fetched its access. A screen reader gets the same facts as sentences: the picture is one labelled image, and the same
// sentences open for everybody behind "Details".

/** A person: a circle with the initial. Mine is filled with the accent. "done": has approved; "ender": ended the access. */
export function Avatar({ p, state, age }: { p: string; state?: "done" | "ender"; age?: number | null }) {
  return (
    <span {...useAged("av" + (isMe(p) ? " is-me" : "") + (state ? " is-" + state : ""), age)}>
      <span data-x="1">{initialOf(p)}</span>
      {state === "done" && <span class="av-ok"><Icon name="check" /></span>}
    </span>
  );
}
/** A place for an approval that is still open: mine, or of the people named. */
export const OpenSlot = ({ mine, text, bare }: { mine?: boolean; text?: string; bare?: boolean }) => <span class={"av is-open" + (mine ? " is-me" : "")}>{bare ? text : text !== undefined && <span data-x="1">{text}</span>}</span>;
export const Bot = ({ fetched }: { fetched?: boolean }) => <span class="bot"><Icon name="robot" />{fetched && <span class="av-ok"><Icon name="check" /></span>}</span>;
/**
 * The cluster as a place: a container with nine cells in it. All cells lit: the whole cluster. One cell lit: one
 * namespace, and a short leader runs from that cell out of the container to its name. No cell lit: nothing reaches it.
 */
export function Grid({ wide, idle, form }: { wide: boolean; idle?: boolean; form: "bare" | "right" | "down" }) {
  const one = form === "right" ? 5 : 7;
  return (
    <svg viewBox={form === "bare" ? "0 0 16 16" : form === "right" ? "0 0 19 16" : "0 0 16 19"} class={"grid9" + (idle ? " is-idle" : "") + " is-" + form} aria-hidden="true" focusable="false">
      <rect x="0.75" y="0.75" width="14.5" height="14.5" rx="3" class="g-box" />
      {Array.from({ length: 9 }, (_, i) => <rect x={2.6 + (i % 3) * 3.9} y={2.6 + Math.floor(i / 3) * 3.9} width="3" height="3" rx="0.7" class={!idle && (wide || i === one) ? "is-lit" : "is-off"} />)}
      {!wide && !idle && form !== "bare" && <path d={form === "right" ? "M13.4 8H19" : "M8 13.4V19"} class="g-lead" />}
    </svg>
  );
}
export interface Target { wide: boolean; names: string[]; idle?: boolean }
/** The target as a node: the grid and its name. */
export function TargetNode({ t, compact, name }: { t: Target; compact?: boolean; name?: string }) {
  return (
    <span class="dg-node dg-target">
      <span class="dg-g"><Grid wide={t.wide} idle={t.idle} form={compact ? "right" : "down"} /></span>
      {name ? <span class="dg-l">{name}</span>
        : t.wide ? <span class="dg-l">{compact ? "cluster" : "whole cluster"}</span>
          : t.names.length ? <span class="dg-l dg-name" data-x="1">{t.names.map(clean).join(", ")}</span> : null}
    </span>
  );
}
export interface Slot { p?: string; open?: boolean; mine?: boolean; can?: string[] }
/**
 * What the diagram shows. by: who made the link; used: an agent used the link; fetched; idle: no agent yet;
 * access: the state of the second connection; slots: one per approval; cut: how it ended, cutBy: who ended it,
 * span: how long it was for; compact: the form in a row; short: a link alone (person, link, agent); plain: no name of
 * its own (inside the legend); names: every part labelled (the legend).
 */
export interface Diagram {
  id?: string; say?: string[]; compact?: boolean; short?: boolean; plain?: boolean;
  by: string | null; used: boolean; fetched?: boolean; idle?: boolean;
  access: "none" | "gate" | "live" | "cut"; slots: Slot[]; fresh?: { from: number; age: number } | null;
  cut?: string | null; cutBy?: string | null; span?: string; target: Target;
  names?: { person: string; link: string; acc: string; target: string };
}
const canText = (can: string[] | undefined): string => { const c = can || []; return c.length > 2 ? initialOf(c[0]) + "+" : c.map(initialOf).join(""); };
/** The link: person to agent. Dashed until an agent has used it. */
export const LinkWire = ({ used, name }: { used: boolean; name?: string }) => (
  <span class="wire wire-link" data-s={used ? "solid" : "dashed"}><span class="wire-line"><span class="wire-ic"><Icon name="link" /></span></span>{name !== undefined && <span class="dg-l">{name}</span>}</span>
);
/** The access: agent to target. `labels: false` leaves the words out (rows, the legend). */
export function AccWire({ m, labels = true }: { m: Diagram; labels?: boolean }) {
  const slots = m.slots.map((s, i) => (s.open
    ? <OpenSlot mine={s.mine} text={s.mine ? initialOf(me().person) : canText(s.can)} />
    : <Avatar p={s.p as string} state="done" age={m.fresh && i >= m.fresh.from ? m.fresh.age : null} />));
  const got = m.slots.filter((s) => !s.open).length;
  const gate = slots.length ? <span class="gate">{slots}</span> : null;
  const wire = (s: string, line: ComponentChildren, label?: ComponentChildren) => <span class="wire wire-acc" data-s={s} data-cut={s === "cut" ? m.cut || undefined : undefined}><span class="wire-line">{line}</span>{labels && label}</span>;
  if (m.access === "gate") return wire("gate", gate, m.names ? <span class="dg-l">{m.names.acc}</span> : <span class="dg-l"><span data-x="1">{`${got} of ${slots.length}`}</span> approved</span>);
  if (m.access === "live") return wire("live", [<span class="pulse" />, gate], <span class="dg-l dg-live">live</span>);
  if (m.access === "cut") {
    // the line runs as far as it got, then it is broken: whoever ended it stands at the break, the rest is grey and the target is dark
    return wire("cut", [
      got ? <span class="gate">{slots.filter((_, i) => !m.slots[i]!.open)}</span> : null,
      <span class="cut-sign" data-s={m.cut || undefined}><Icon name={END_ICON[m.cut || ""] || "x"} />{m.cutBy && <Avatar p={m.cutBy} state="ender" />}</span>,
    ], m.span ? <span class="dg-l dg-span"><Ring /><span data-x="1">{m.span}</span></span> : null);
  }
  return wire("none", null);
}
export function DiagramEl({ m }: { m: Diagram }) {
  const c = !!m.compact, n = m.names;
  const kids = [
    <span class="dg-node dg-person">
      <span class="dg-g">{m.by ? <Avatar p={m.by} /> : <span class="av is-open" />}</span>
      {c ? null : n ? <span class="dg-l">{n.person}</span> : m.by ? <span class="dg-l" data-x="1">{isMe(m.by) ? "you" : clean(m.by)}</span> : null}
    </span>,
    <LinkWire used={m.used} name={n ? n.link : undefined} />,
    <span class={"dg-node dg-agent" + (m.idle ? " is-idle" : "")}><span class="dg-g"><Bot fetched={m.fetched} /></span>{!c && <span class="dg-l">agent</span>}</span>,
    // a link in a row or on its own view ends at the agent: whose it is and whether an agent has used it
    !m.short && <AccWire m={m} labels={!c} />,
    !m.short && <TargetNode t={m.target} compact={c} name={n && n.target} />,
  ];
  if (c) return <span class="dg dg-s" aria-hidden="true">{kids}</span>;
  if (m.plain) return <div class="dg" aria-hidden="true">{kids}</div>;
  return <div class="dg-box"><div class={"dg" + (m.short ? " dg-short" : "")} role="img" aria-label={(m.say || []).join(" ")} id={"dg-" + m.id}>{kids}</div></div>;
}
/** The picture in words, for everybody: the first thing behind "Details". */
export const Words = ({ say }: { say: string[] }) => <div class="words">{say.map((t) => <p>{t}</p>)}</div>;

// ---------------------------------------------------------------- one kind of access, and what a link offers

/** One kind of access, in the same signs as everywhere: name and risk meter, the longest time, where it reaches, what it can do, the approvals it needs. */
export function EntBlock({ e }: { e: Entitlement }) {
  const max = parseMax(e);
  const names = e.namespaces.includes("*") ? ["any"] : e.namespaces;
  const q = Math.max(1, e.quorum || 1);
  return (
    <>
      <span class="ent-top">
        <span class="row-what"><span class="ent-name" data-x="1">{clean(e.name)}</span> <Meter marks={e.marks} /></span>
        <span class="ent-max"><Sr> access up to </Sr><Ring /><span data-x="1">{max ? dur(max) : e.max_ttl}</span></span>
      </span>
      <span class="ent-desc" data-x="1">{e.description || ""}</span>
      <span class="row-dg">
        <Sr>{e.cluster_wide ? " whole cluster. " : ` one namespace: ${names.map(clean).join(", ")}. `}</Sr>
        <span class="dg dg-s" aria-hidden="true"><TargetNode t={{ wide: e.cluster_wide, names }} compact /></span>
        {e.marks.length > 0 && <Sr>{` ${e.marks.map(clean).join(", ")}. `}</Sr>}
        {/* one approval, mine, is the normal case and has no sign; a kind that needs more shows the gate with its places */}
        {q > 1 && <span class="gate" aria-hidden="true">{Array.from({ length: q }, (_, i) => <OpenSlot mine={i === 0} text={i === 0 ? initialOf(me().person) : undefined} />)}</span>}
        <Sr>{q === 1 ? " needs 1 approval" : ` needs ${q} approvals`}</Sr>
      </span>
    </>
  );
}
/** The kinds a link offers, as signs in a row: one small cluster per kind, all lit or one cell lit. */
export const OfferSigns = ({ l }: { l: Link }) => (
  <span class="offer-signs" aria-hidden="true">{l.entitlements.map((n) => { const e = entOf(n); return <Grid wide={!!e?.cluster_wide} idle={!e} form="bare" />; })}</span>
);
