// Home: what needs me, what waits for another approver, what is live, which links are open; and the one thing I come
// here to do: give an agent access. History: what ended, and what I decided.
import { Component } from "preact";
import type { ComponentChildren } from "preact";
import { useLayoutEffect } from "preact/hooks";
import { PUSH_TEXT, giveNow, saveSteps, stepsState, togglePush } from "./actions";
import { Bar } from "./dock";
import { Icon } from "./icons";
import type { IconName } from "./icons";
import { clean } from "./model";
import { Btn, NoteBox, useFocusKept } from "./parts";
import { LinkList, ReqList } from "./rows";
import { S, emit, me, mineLink } from "./state";
import { calm } from "./time";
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
 * cluster: every "nothing" is scoped, and the view says one time which kinds it covers: a filter sign with their
 * names; a press says it in words.
 */
function Scope({ id, which }: { id: string; which: "now" | "history" }) {
  const kinds = me().entitlements.map((e) => clean(e.name)), open = S.scopeOpen === which;
  return (
    <p class="scope-line" id={id} hidden={!S.loaded}>
      <Btn class="quiet scope-btn" aria-expanded={open ? "true" : "false"} aria-label={`These lists show ${kinds.length === 1 ? "1 kind" : `${kinds.length} kinds`} of access. Which ones`}
        onClick={() => { S.scopeOpen = open ? null : which; emit(); }}><Icon name="filter" /><span data-x="1">{kinds.join(", ")}</span></Btn>
      {open && <span class="scope-say" role="status">{kinds.length ? `Only what you can approve: ${kinds.join(", ")}. Other access is not shown to you.` : "You cannot approve any kind of access, so nothing is shown to you."}</span>}
    </p>
  );
}

const onIOS = (): boolean => /iPad|iPhone|iPod/.test(navigator.userAgent) || (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1);
const standalone = (): boolean => window.matchMedia("(display-mode: standalone)").matches || (navigator as Navigator & { standalone?: boolean }).standalone === true;
type StepKey = "install" | "push" | "first";
interface Step { k: StepKey; done: boolean; title: string; text: string; go?: string | null; note?: string }
const DONE: Record<StepKey, string> = { install: "On your Home Screen", push: "Notifications are on for this device", first: "First access given" };
const SKIP: Record<StepKey, string> = { install: "Home Screen: skipped", push: "Notifications: skipped", first: "First access: skipped" };
/**
 * The first day: after the passkey exists there are up to three things left: add the app to the Home Screen (iOS only,
 * and there it comes first, because notifications work only from there), turn on notifications, give an agent access
 * for the first time. Each can be skipped, the list picks up where it was left, and when nothing is open it never
 * shows again.
 */
function Steps() {
  const st = stepsState(), p = S.push;
  const hide = !S.loaded || !!st.done || p.state === "checking";
  const needInstall = onIOS() && !standalone();
  const items: Step[] = [];
  if (onIOS()) items.push({ k: "install", done: !needInstall, title: "Add vibegrant to your Home Screen", text: "In Safari press Share, then \u201cAdd to Home Screen\u201d. Open vibegrant from there: on an iPhone or iPad notifications work only that way." });
  items.push({
    k: "push", done: p.state === "on", title: "Turn on notifications",
    text: needInstall ? "Possible after the step above." : p.state === "blocked" ? PUSH_TEXT.blocked : p.state === "unsupported" ? "Not possible in this browser. Keep vibegrant open to see when an agent asks." : "So this device tells you when an agent asks. Without them you see a request only while vibegrant is open.",
    go: !needInstall && (p.state === "off" || p.state === "unknown") ? "Turn on" : null,
    note: p.note && p.note.kind === "err" ? `${p.note.lead} ${p.note.text}` : "",
  });
  items.push({ k: "first", done: !!st.made || S.links.some(mineLink), title: "Give your agent access for the first time", text: "Press \u201cGive access\u201d below when your agent needs the cluster." });
  const open = hide ? [] : items.filter((i) => !i.done && !st[i.k]);
  // the last step was done here a moment ago: say so, and leave the card until the person has seen it
  const ready = !hide && !open.length && S.stepsSeen;
  useFocusKept("steps", "#h-now");
  useLayoutEffect(() => {
    if (hide) return;
    if (open.length) S.stepsSeen = true;
    else if (!ready) saveSteps({ ...st, done: true });
    else if (document.activeElement === document.body) document.querySelector<HTMLElement>('#steps [data-k="ack"]')?.focus({ preventScroll: true });
  });
  const doneLine = (i: Step) => <li class="is-done"><Icon name={(i.done ? "check" : "x") as IconName} /><span class="steps-t">{i.done ? DONE[i.k] : SKIP[i.k]}</span></li>;
  const folded = S.lists.need.length > 0 && !S.stepsOpen, total = items.length + 1;
  return (
    <section id="steps" class="steps" aria-labelledby="steps-h" hidden={hide || (!open.length && !ready)}>
      {ready && <>
        <h2 class="sec-h" id="steps-h">You are ready</h2>
        <ol class="steps-list">{items.map(doneLine)}</ol>
        <div class="steps-go"><Btn onClick={() => { S.stepsSeen = false; saveSteps({ ...stepsState(), done: true }); emit(); document.getElementById("h-now")?.focus({ preventScroll: true }); }} data-k="ack">OK</Btn></div>
      </>}
      {open.length > 0 && <>
        <h2 class="sec-h" id="steps-h">Get ready<span class="sec-n">{`${total - open.length} of ${total} done`}</span></h2>
        {folded
          ? <div class="steps-go"><Btn aria-expanded="false" onClick={() => { S.stepsOpen = true; emit(); }} data-k="open">{open.length === 1 ? "Show the 1 step left" : `Show the ${open.length} steps left`}</Btn></div>
          : (
            <ol class="steps-list">
              {st.fresh && <li class="is-done"><Icon name="check" /><span class="steps-t">Passkey created</span></li>}
              {items.map((i) => (i.done || st[i.k] ? (i.done || st.fresh ? doneLine(i) : null) : (
                <li key={i.k}>
                  <span class="steps-mark" aria-hidden="true" />
                  <span class="steps-t"><b>{i.title}</b><span class="sub">{i.text}</span>{i.note && <span class="fail-line" role="alert">{i.note}</span>}</span>
                  <span class="steps-go">
                    {i.go && <Btn busy={p.busy} onClick={togglePush} data-k={"go-" + i.k}>{i.go}</Btn>}
                    <Btn class="quiet" aria-label={`Skip: ${i.title}`} onClick={() => { saveSteps({ ...stepsState(), [i.k]: "skipped" }); emit(); }} data-k={"skip-" + i.k}>Skip</Btn>
                  </span>
                </li>
              )))}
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
  const L = S.lists, making = useMaking("home");
  const part = (id: string, h: string, title: string, list: ComponentChildren, any: boolean) => <section id={id} aria-labelledby={h} hidden={!any}><h2 class="sec-h" id={h}>{title}</h2>{list}</section>;
  return (
    <>
      <h1 class="vh" id="h-now" tabIndex={-1}>Home</h1>
      {part("sec-need", "h-need", "Needs you", <ReqList id="list-need" items={L.need} />, L.need.length > 0)}
      {part("sec-mine", "h-mine", "Waiting", <ReqList id="list-mine" items={L.mine} />, L.mine.length > 0)}
      {part("sec-live", "h-live", "Live", <ReqList id="list-live" items={L.live} />, L.live.length > 0)}
      {part("sec-run", "h-run", "Open links", <LinkList id="list-ready" items={L.ready} />, L.ready.length > 0)}
      <Steps />
      <p class="empty-line" id="empty-now" hidden={!S.loaded || L.need.length + L.mine.length + L.live.length + L.ready.length > 0}>Nothing that you can approve is waiting or live.</p>
      <Scope id="scope-now" which="now" />
      <Bar home side={side}>
        {making.note("give-note")}
        <div class="tk-go">
          <Btn id="give-now" class="primary" busy={making.busy} off={making.busy} onClick={giveNow} aria-describedby="give-what">{making.label || [<Icon name="robot" />, "Give access"]}</Btn>
          <span class="vh" id="give-what">Makes a link for your agent. The agent asks through it, and you decide.</span>
          <a class="btn" href="#give" id="give" aria-label="Choose what the link offers"><Icon name="choose" />Choose</a>
        </div>
      </Bar>
    </>
  );
}
const NEWEST = 8;
export function History() {
  const L = S.lists;
  return (
    <>
      <h1 class="vh" id="h-history" tabIndex={-1}>History</h1>
      <ReqList id="list-past" items={S.pastAll ? L.past : L.past.slice(0, NEWEST)} />
      <Btn id="past-more" class="quiet" onClick={() => { S.pastAll = !S.pastAll; emit(); }} hidden={L.past.length <= NEWEST}>{S.pastAll ? `Show the newest ${NEWEST}` : `Show all ${L.past.length}`}</Btn>
      <section id="sec-unused" aria-labelledby="h-unused" hidden={!L.unused.length}><h2 class="sec-h" id="h-unused">Links no agent used</h2><LinkList id="list-unused" items={L.unused} /></section>
      <p class="empty-line" id="empty-past" hidden={!S.loaded || L.past.length + L.unused.length > 0}>Nothing that you can approve has ended in the last 7 days.</p>
      <Scope id="scope-past" which="history" />
    </>
  );
}
