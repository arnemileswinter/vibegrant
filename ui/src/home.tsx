// Home: what needs me, what waits for another approver, what is live, which links are open; and the one thing I come
// here to do: give an agent access. History: what ended, and what I decided.
import { Component } from "preact";
import type { ComponentChildren } from "preact";
import { useLayoutEffect } from "preact/hooks";
import { PUSH_TEXT, defaultSetup, giveNow, saveSteps, stepsState, togglePush } from "./actions";
import { Bar } from "./dock";
import { Icon } from "./icons";
import type { IconName } from "./icons";
import { clean, endedAt } from "./model";
import type { Req } from "./model";
import { Btn, NoteBox, Sr, useFocusKept } from "./parts";
import { LinkList, ReqList } from "./rows";
import { S, emit, isWide, me, mineLink, toast } from "./state";
import { calm, day, dur, parseDur } from "./time";
import { cancelCeremony } from "./webauthn";

/**
 * Rows move to their new place where the eye can follow them (FLIP), and new rows rise. The lists are measured right
 * before the tree changes and right after; a long trip is shortened: the row arrives from the direction it came from,
 * it does not fly across the page. The row that the person is at (the focused one, else the first in view) stays where
 * it is on the screen.
 */
type Rects = { order: string; at: Map<string, DOMRect>; anchor: HTMLElement | null; top: number };
const slips = (): HTMLElement[] => [...document.querySelectorAll<HTMLElement>("article.slip[data-id]")];
export class Moves extends Component<{ children: ComponentChildren }> {
  getSnapshotBeforeUpdate(): Rects | null {
    if (S.firstPaint) return null;
    const snap: Rects = { order: slips().map((n) => n.parentElement!.id + n.dataset.id).join(), at: new Map(), anchor: null, top: 0 };
    const held = document.activeElement?.closest<HTMLElement>(".slip") || null;
    for (const n of slips()) {
      const b = n.getBoundingClientRect();
      if (!b.width) continue;
      snap.at.set(n.dataset.id!, b);
      if (n === held || (snap.anchor !== held && b.bottom > 60 && b.top < window.innerHeight && (!snap.anchor || b.top < snap.top))) { snap.anchor = n; snap.top = b.top; }
    }
    return snap;
  }
  componentDidUpdate(_p: unknown, _s: unknown, snap: Rects | null): void {
    if (!snap || snap.order === slips().map((n) => n.parentElement!.id + n.dataset.id).join()) return;
    if (snap.anchor && snap.anchor.isConnected) {
      const delta = snap.anchor.getBoundingClientRect().top - snap.top;
      if (Math.abs(delta) > 1) window.scrollBy(0, delta);
    }
    if (calm() || document.hidden || typeof Element.prototype.animate !== "function") return;
    const easing = "cubic-bezier(.2,.7,.2,1)";
    for (const n of slips()) {
      const a = snap.at.get(n.dataset.id!), b = n.getBoundingClientRect();
      if (!b.width) continue;
      if (!a) { n.animate([{ opacity: 0, transform: "translateY(10px)" }, { opacity: 1, transform: "none" }], { duration: 220, easing }); continue; }
      let dx = a.left - b.left, dy = a.top - b.top;
      if (Math.abs(dx) < 2 && Math.abs(dy) < 2) continue;
      const far = Math.hypot(dx, dy) > 260;
      if (far) { const k = 120 / Math.hypot(dx, dy); dx *= k; dy *= k; }
      n.animate([{ transform: `translate(${dx}px, ${dy}px)`, opacity: far ? 0.2 : 1 }, { transform: "none", opacity: 1 }], { duration: far ? 240 : 200, easing });
    }
  }
  render(): ComponentChildren { return this.props.children; }
}

/**
 * The server sends a person only the kinds of access that they can approve. So nothing here speaks for the whole
 * cluster: the view says in one plain sentence which kinds it covers.
 */
function Scope({ id }: { id: string }) {
  const kinds = me().entitlements.map((e) => clean(e.name));
  return (
    <p class="scope-line" id={id} hidden={!S.loaded}>
      <Icon name="filter" />{kinds.length ? <span>you approve: <span data-x="1">{kinds.join(", ")}</span></span> : "You may not approve any kind of access."}
      <Sr> Requests for other kinds of access are not shown to you.</Sr>
    </p>
  );
}

const onIOS = (): boolean => /iPad|iPhone|iPod/.test(navigator.userAgent) || (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1);
const standalone = (): boolean => window.matchMedia("(display-mode: standalone)").matches || (navigator as Navigator & { standalone?: boolean }).standalone === true;
type StepKey = "install" | "push" | "first";
interface Step { k: StepKey; done: boolean; title: string; text: string; go?: string | null; act?: () => void; note?: string }
const DONE: Record<StepKey, string> = { install: "On your Home Screen", push: "Notifications are on for this device", first: "Link made for your agent" };
const SKIP: Record<StepKey, string> = { install: "Home Screen: skipped", push: "Notifications: skipped", first: "First access: skipped" };
/**
 * The first day: after the passkey exists there are up to three things left: add the app to the Home Screen (iOS only,
 * and there it comes first, because notifications work only from there), turn on notifications, give an agent access
 * for the first time. Each can be skipped, the list picks up where it was left, and when nothing is open it never
 * shows again.
 */
/**
 * Notifications are what makes an approver reachable. While they are off on a device that is in use (something is
 * waiting, live or open), that stands on top of Home, not in a list further down, until the person turns them on or
 * says "not now".
 */
const pushOff = (): boolean => S.push.state === "off" || S.push.state === "unknown";
function inUse(): boolean { const L = S.lists; return L.need.length + L.mine.length + L.live.length + L.ready.length > 0; }
const notifyOnTop = (): boolean => S.loaded && pushOff() && !(onIOS() && !standalone()) && !stepsState().push && inUse();
/** The notice that notifications are off. `link`: on the page of a new link, the moment a request will follow
 *  (shown there on a narrow screen only; a wide screen has Home, with this notice, beside it). */
export function Notify({ link }: { link?: boolean }) {
  const p = S.push;
  // on Home a "not now" is kept; at a new link the state shows again, because a request is about to come
  // the notice leaves when it worked; a short message says that it worked (leaving alone could also mean "not now")
  const turnOn = async () => { await togglePush(); if (S.push.state === "on") { toast("Notifications are on for this device."); emit(); } };
  if (link ? !(S.loaded && pushOff() && !(onIOS() && !standalone())) || isWide() : !notifyOnTop()) return null;
  return (
    <section id="notify" class={link ? "notify notify-link" : "notify"} aria-labelledby="notify-h">
      <Icon name="bell-off" />
      <div class="notify-t">
        <h2 id="notify-h">Notifications off</h2>
        <p class="notify-sub">you miss requests</p>
        {p.note && p.note.kind === "err" && <p class="fail-line" role="alert">{`${p.note.lead} ${p.note.text}`}</p>}
      </div>
      <div class="notify-go">
        <Btn class={link ? "" : "primary"} busy={p.busy} onClick={turnOn} aria-describedby="notify-what" data-k="notify-on">Turn on</Btn>
        <Btn class="quiet" aria-label="Not now" onClick={() => { saveSteps({ ...stepsState(), push: "skipped" }); emit(); }} data-k="notify-skip"><Icon name="x" /></Btn>
        <Sr><span id="notify-what">Without notifications you see a request only while vibegrant is open.</span></Sr>
      </div>
    </section>
  );
}
function Steps() {
  const st = stepsState(), p = S.push;
  const hide = !S.loaded || !!st.done || p.state === "checking";
  const needInstall = onIOS() && !standalone();
  const items: Step[] = [];
  if (onIOS()) items.push({ k: "install", done: !needInstall, title: "Add vibegrant to your Home Screen", text: "In Safari press Share, then \u201cAdd to Home Screen\u201d. Open vibegrant from there: on an iPhone or iPad notifications work only that way." });
  if (!notifyOnTop()) items.push({
    k: "push", done: p.state === "on", title: "Turn on notifications",
    text: needInstall ? "Possible after the step above." : p.state === "blocked" ? PUSH_TEXT.blocked : p.state === "unsupported" ? "Not possible in this browser. Keep vibegrant open to see when an agent asks." : "Without them you miss requests.",
    go: !needInstall && (p.state === "off" || p.state === "unknown") ? "Turn on" : null, act: togglePush,
    note: p.note && p.note.kind === "err" ? `${p.note.lead} ${p.note.text}` : "",
  });
  items.push({ k: "first", done: !!st.made || S.links.some(mineLink), title: "Make a link for your agent (button below)", text: "" });
  const open = hide ? [] : items.filter((i) => !i.done && !st[i.k]);
  // the last step was done here a moment ago: say so, and leave the card until the person has seen it
  const ready = !hide && !open.length && S.stepsSeen && !notifyOnTop();
  useFocusKept("steps", "#h-now");
  useLayoutEffect(() => {
    if (hide) return;
    if (open.length) S.stepsSeen = true;
    else if (!ready) saveSteps({ ...st, done: true });
    else if (document.activeElement === document.body) document.querySelector<HTMLElement>('#steps [data-k="ack"]')?.focus({ preventScroll: true });
  });
  const doneLine = (i: Step) => <li class="is-done"><Icon name={(i.done ? "check" : "x") as IconName} /><span class="steps-t">{i.done ? DONE[i.k] : SKIP[i.k]}</span></li>;
  // the card keeps one form: it stands under the lists, so it pushes nothing away and has no need to fold
  const folded = false, total = items.length + (st.fresh ? 1 : 0);
  const doneCount = total - open.length;
  return (
    <section id="steps" class="steps" aria-labelledby="steps-h" hidden={hide || (!open.length && !ready)}>
      {ready && <>
        <h2 class="sec-h" id="steps-h">You are ready</h2>
        <ol class="steps-list">{items.map(doneLine)}</ol>
        <div class="steps-go"><Btn onClick={() => { S.stepsSeen = false; saveSteps({ ...stepsState(), done: true }); emit(); document.getElementById("h-now")?.focus({ preventScroll: true }); }} data-k="ack">OK</Btn></div>
      </>}
      {open.length > 0 && <>
        <h2 class="sec-h" id="steps-h">Get ready<span class="sec-n">{`${doneCount} of ${total} done`}</span></h2>
        {folded
          ? <div class="steps-go"><Btn aria-expanded="false" onClick={() => { S.stepsOpen = true; emit(); }} data-k="open">{open.length === 1 ? "Show the 1 step left" : `Show the ${open.length} steps left`}</Btn></div>
          : (
            <ol class="steps-list">
              {st.fresh && <li class="is-done"><Icon name="check" /><span class="steps-t">Passkey created</span></li>}
              {items.filter((i) => i.done || st[i.k]).map((i) => (i.done || st.fresh ? doneLine(i) : null))}
              {items.filter((i) => !(i.done || st[i.k])).map((i) => (
                <li key={i.k}>
                  <span class="steps-mark" aria-hidden="true">{String(doneCount + 1 + open.indexOf(i))}</span>
                  <span class="steps-t"><b>{i.title}</b>{i.text && <span class="sub">{i.text}</span>}{i.note && <span class="fail-line" role="alert">{i.note}</span>}</span>
                  <span class="steps-go">
                    {i.go && <Btn class="primary" busy={i.k === "push" ? p.busy : S.making?.from === "home"} onClick={i.act} data-k={"go-" + i.k}>{i.go}</Btn>}
                    <Btn class="quiet" aria-label={`Skip: ${i.title}`} onClick={() => { saveSteps({ ...stepsState(), [i.k]: "skipped" }); emit(); }} data-k={"skip-" + i.k}>Skip</Btn>
                  </span>
                </li>
              ))}
            </ol>
          )}
      </>}
    </section>
  );
}

const MAKING = { prepare: "Preparing", passkey: "Waiting for your passkey", send: "Creating the link" };
/** What the button that makes a link says and what stands beside it: what it waits for (with Cancel), or why no link was made. */
export function useMaking(from: "home" | "give") {
  const phase = S.making && S.making.from === from ? S.making.phase : null;
  return {
    busy: !!phase, label: phase ? MAKING[phase] : null,
    note: (id: string) => (
      <NoteBox id={id} note={S.makeNote && S.makeNote.from === from ? S.makeNote.note : null}>
        {phase === "passkey" && [<p>Your device asks for your fingerprint, face or PIN.</p>, <Btn onClick={cancelCeremony}>Cancel</Btn>]}
      </NoteBox>
    ),
  };
}
export function Home({ side }: { side: boolean }) {
  const L = S.lists, making = useMaking("home"), d = defaultSetup();
  const part = (id: string, h: string, title: string, list: ComponentChildren, any: boolean) => <section id={id} aria-labelledby={h} hidden={!any}><h2 class="sec-h" id={h}>{title}</h2>{list}</section>;
  return (
    <>
      <h1 class="vtitle" id="h-now" tabIndex={-1}>Home</h1>
      <Notify />
      {part("sec-need", "h-need", "Needs you", <ReqList id="list-need" items={L.need} />, L.need.length > 0)}
      {part("sec-mine", "h-mine", "Waiting", <ReqList id="list-mine" items={L.mine} />, L.mine.length > 0)}
      {part("sec-live", "h-live", "Live", <ReqList id="list-live" items={L.live} />, L.live.length > 0)}
      {part("sec-run", "h-run", "Open links", <LinkList id="list-ready" items={L.ready} />, L.ready.length > 0)}
      <Steps />
      <p class="empty-line" id="empty-now" hidden={!S.loaded || L.need.length + L.mine.length + L.live.length + L.ready.length > 0}>Nothing waiting. Nothing live.</p>
      <Scope id="scope-now" />
      <Bar home side={side}>
        {making.note("give-note")}
        {/* what one press makes, before the press. Common region: the line and its two buttons are one card,
            so the line reads as "this is what New link makes" and not as a state of the page */}
        <div class="give-box">
        <p class="give-what" id="give-what">
          <Sr>Makes a link for your agent. Through it the agent can ask for </Sr>
          {d.entitlements.length
            ? <><Icon name="link" /><b data-x="1">{d.entitlements.map(clean).join(", ")}</b><span class="askn"><span class="asks-signs" aria-hidden="true">{Array.from({ length: d.max_requests }, () => <span><Icon name="agent" /></span>)}</span><span class="asks-n">may ask {d.max_requests}{"\u00d7"}</span></span><span class="give-t"><Icon name="clock" />open {dur(parseDur(d.valid))}</span></>
            : <><Icon name="link" /><span>choose what the link offers</span></>}
        </p>
        <div class="tk-go">
          <Btn id="give-now" class={side || L.need.length ? "" : "primary"} busy={making.busy} off={making.busy} onClick={giveNow} aria-describedby="give-what">{making.label || [<Icon name="link" />, <Icon name="arrow" />, <Icon name="robot" />, "New link"]}</Btn>
          <a class="btn" href="#give" id="give" aria-label="Another link: choose what it offers and its limits"><Icon name="choose" />Choose</a>
        </div>
        </div>
      </Bar>
    </>
  );
}
const NEWEST = 8;
/** History is a log: the newest end first, under the day it happened on. */
function byDay(items: Req[]): [string, Req[]][] {
  const out: [string, Req[]][] = [];
  for (const r of items) {
    const name = day(endedAt(r)).trim() || "today";
    const last = out[out.length - 1];
    if (last && last[0] === name) last[1].push(r); else out.push([name, [r]]);
  }
  return out;
}
export function History() {
  const L = S.lists;
  return (
    <>
      <h1 class="vtitle" id="h-history" tabIndex={-1}>History</h1>
      {byDay(S.pastAll ? L.past : L.past.slice(0, NEWEST)).map(([name, items], i) => (
        <section key={name} aria-labelledby={"h-day-" + i}>
          <h2 class="sec-h sec-day" id={"h-day-" + i}>{name.slice(0, 1).toUpperCase() + name.slice(1)}</h2>
          <ReqList id={i ? "list-past-" + i : "list-past"} items={items} />
        </section>
      ))}
      <Btn id="past-more" class="quiet" onClick={() => { S.pastAll = !S.pastAll; emit(); }} hidden={L.past.length <= NEWEST}>{S.pastAll ? `Show the newest ${NEWEST}` : `Show all ${L.past.length}`}</Btn>
      <section id="sec-unused" aria-labelledby="h-unused" hidden={!L.unused.length}><h2 class="sec-h" id="h-unused">Links no agent used</h2><LinkList id="list-unused" items={L.unused} /></section>
      <p class="empty-line" id="empty-past" hidden={!S.loaded || L.past.length + L.unused.length > 0}>Nothing has ended in the last 7 days.</p>
      <Scope id="scope-past" />
    </>
  );
}
