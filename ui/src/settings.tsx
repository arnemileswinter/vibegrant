// Settings: notifications (and every device that gets them), who is signed in, what this person can approve, and how
// to read the signs.
import { useEffect, useRef, useState } from "preact/hooks";
import { PUSH_TEXT, errNote, legendClosed, openLegend, removeDevice, sessionEnd, signOut, togglePush } from "./actions";
import { Ago, Icon } from "./icons";
import { clean, initialOf } from "./model";
import { Btn, EntBlock, MARK_WORDS, Meter, NoteBox, Sr, Avatar, AccWire, Bot, DiagramEl, Grid, LinkWire, OpenSlot } from "./parts";
import type { Diagram } from "./parts";
import { S, emit, me } from "./state";
import type { Note } from "./state";
import { at } from "./time";

/** The push service of a device, by the name people know: the browser or the maker of the phone. */
function serviceName(host: string | null): string {
  const h = String(host || "");
  const known = /(^|\.)googleapis\.com$|(^|\.)google\.com$/.test(h) ? "Google (Chrome or Android)" : /(^|\.)push\.apple\.com$/.test(h) ? "Apple (iPhone, iPad or Mac)" : /(^|\.)mozilla\.com$/.test(h) ? "Mozilla (Firefox)" : /(^|\.)windows\.com$/.test(h) ? "Microsoft (Windows or Edge)" : "";
  return known || clean(h || "an unknown service");
}
function Notifications() {
  const p = S.push, on = p.state === "on", list = p.devices || [];
  // removing another device asks first, like every action that takes something away; this device has the switch
  const [asking, setAsking] = useState("");
  return (
    <div class="setting">
      <Icon name="bell" />
      <div class="setting-text"><h2 id="push-label">Notifications</h2><p id="push-state" class="setting-state">{PUSH_TEXT[p.state]}</p></div>
      <button type="button" class="switch" id="push-switch" role="switch" aria-checked={on ? "true" : "false"} aria-labelledby="push-label" aria-describedby="push-state"
        aria-disabled={p.state === "unsupported" || p.state === "checking" ? "true" : undefined} aria-busy={p.busy ? "true" : undefined} onClick={togglePush}>
        <span class="switch-track" aria-hidden="true"><span class="switch-thumb" /></span>
        <span class="switch-word" id="push-word">{on ? "On" : "Off"}</span>
      </button>
      <NoteBox id="push-note" class="note setting-note" note={p.note} />
      {/* every device that gets this person's notifications, this one marked, each removable */}
      <div class="setting-note devices" id="push-devices">
        {list.length > 0 && <h3>{list.length === 1 ? "1 device gets your notifications" : `${list.length} devices get your notifications`}</h3>}
        {list.length > 0 && (
          <ul>
            {list.map((d) => (
              <li class="device" key={d.id}>
                <span class="device-t">
                  <b>{d.id === p.here ? "This device" : "Another device"}</b>
                  <span class="sub pair"><span>notifications come through {serviceName(d.service)}</span>{d.added ? <span>added <Ago t={d.added} /></span> : null}</span>
                </span>
                {d.id === p.here ? null
                  : <Btn class="danger" off={asking === d.id} aria-expanded={asking === d.id ? "true" : "false"} onClick={() => setAsking(d.id)} aria-label={`Remove the other device (${clean(d.service || "")})`} busy={p.removing === d.id} data-k={"rm-" + d.id}>{p.removing === d.id ? "Removing…" : "Remove"}</Btn>}
                {asking === d.id && (
                  <div class="confirm-box device-q" role="group" aria-label="Remove this device?">
                    <p class="confirm-q">Remove this device? It gets no more notifications for you.</p>
                    <div class="confirm-go confirm-stack">
                      <Btn class="confirm" onClick={() => { setAsking(""); removeDevice(d.id); }} data-k="yes">Yes, remove</Btn>
                      <Btn onClick={() => setAsking("")} data-k="keep">Keep device</Btn>
                    </div>
                  </div>
                )}
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  );
}
/** Sign out asks first: it ends the sign-in on all devices. The question opens under the row; the pressed button stays where it is, the focus goes to the safe answer. */
function Session() {
  const [state, setState] = useState<"" | "ask" | "busy">("");
  const [note, setNote] = useState<Note | null>(null);
  const button = useRef<HTMLButtonElement>(null), stay = useRef<HTMLButtonElement>(null);
  // the question must be in sight, clear of the navigation at the bottom
  useEffect(() => { if (state === "ask") { stay.current?.focus(); stay.current?.closest(".setting")?.scrollIntoView({ block: "nearest" }); } }, [state]);
  const end = sessionEnd();
  async function yes(): Promise<void> {
    setState("busy");
    try { await signOut(); } catch (e) { setState(""); setNote(errNote("Not signed out.", e, "You are still signed in.")); }
  }
  return (
    <div class="setting">
      <Icon name="person" />
      <div class="setting-text">
        <h2><Sr>Signed in as </Sr><span id="me-name">{me().person}</span></h2>
        <p class="setting-state" id="session-state">{(end ? `Signed in until ${at(end)}. ` : "A sign-in lasts 12 hours. ") + "Sign out ends it on all your devices."}</p>
      </div>
      <button type="button" class="btn danger" id="logout" ref={button} aria-busy={state === "busy" ? "true" : undefined} aria-disabled={state ? "true" : undefined}
        onClick={() => { if (!state) { setNote(null); setState("ask"); } }}>{state === "busy" ? "Signing out" : "Sign out"}</button>
      <NoteBox id="logout-note" class="note setting-note" note={note}>
        {state === "ask" && [
          <p class="confirm-q">Sign out? This ends your sign-in on all your devices.</p>,
          <div class="confirm-go confirm-stack">
            <button type="button" class="btn confirm" data-out="yes" onClick={yes}>Yes, sign out</button>
            <button type="button" class="btn" data-out="stay" ref={stay} onClick={() => { setState(""); button.current?.focus(); }}>Stay signed in</button>
          </div>,
        ]}
      </NoteBox>
    </div>
  );
}
function Catalogue() {
  const [open, setOpen] = useState(false);
  const list = me().entitlements;
  return (
    <div class="setting">
      <Icon name="check" />
      <div class="setting-text">
        <h2>You can approve</h2>
        <p class="setting-state" id="cat-state">{list.length ? `${list.length === 1 ? "1 kind" : `${list.length} kinds`} of access: ${list.map((e) => e.name).join(", ")}.` : "Nothing. Ask your administrator to add you as an approver."}</p>
      </div>
      <Btn id="cat-open" aria-expanded={open ? "true" : "false"} aria-controls="catalogue" hidden={!list.length} onClick={() => setOpen(!open)}>{open ? "Hide" : list.length === 1 ? "Show it" : `Show all ${list.length}`}</Btn>
      <div id="catalogue" class="setting-note stack stack-rows" hidden={!open}>
        {list.map((e) => <article class="slip" aria-label={e.name} data-form="row" key={e.name}><div class="cat"><EntBlock e={e} /></div></article>)}
      </div>
    </div>
  );
}
export function Settings() {
  return (
    <>
      <h1 class="vtitle" id="h-settings" tabIndex={-1}>Settings</h1>
      <div class="ticket">
        <Notifications />
        <Session />
        <Catalogue />
        <div class="setting">
          <Icon name="eye" />
          <div class="setting-text"><h2>What the signs mean</h2><p class="setting-state">The pictures of an access, each part with its name.</p></div>
          <Btn id="help-open" aria-haspopup="dialog" onClick={() => openLegend(false)}>Show the signs</Btn>
        </div>
      </div>
    </>
  );
}

/**
 * How to read the pictures: the diagram one time with every part named, then the forms that a part can take. Pictures
 * with one or two words each; a screen reader gets the same as a list of sentences. Opened from Settings and from the
 * view of an access ("Signs"), never by itself: nobody has to study it before the first use.
 */
export function Legend() {
  const dialog = useRef<HTMLDialogElement>(null);
  const open = S.legend;
  // the dialog opens and closes with the state; Escape closes it too, and the state follows
  const show = (d: HTMLDialogElement | null) => {
    (dialog as { current: HTMLDialogElement | null }).current = d;
    if (d && open && !d.open) d.showModal();
    if (d && !open && d.open) d.close();
  };
  function closed(): void {
    const first = S.legend?.first;
    S.legend = null;
    legendClosed();
    emit();
    if (!first) (document.getElementById("help-open") || document.querySelector<HTMLElement>('#req [data-k="signs"]'))?.focus();
  }
  const who = S.me ? S.me.person : "you";
  const base: Diagram = { plain: true, by: who, used: true, access: "gate", slots: [], target: { wide: false, names: [], idle: true } };
  const part = (pic: preact.ComponentChildren, word: string) => <li><span class="lg-pic" aria-hidden="true">{pic}</span><span class="lg-w">{word}</span></li>;
  const line = (m: Partial<Diagram>) => <AccWire m={{ ...base, ...m }} labels={false} />;
  return (
    <dialog id="help" class="help" aria-labelledby="help-title" ref={show} onClose={closed}>
      <div class="help-head">
        <h2 id="help-title">What the signs mean</h2>
        <Btn class="quiet" aria-label="Close" onClick={() => dialog.current?.close()} data-k="x"><Icon name="x" /></Btn>
      </div>
      <div id="legend" class="lg">
        {open && <>
          <Sr>A picture shows every access, read from left to right: the person whose link it is, the link, the agent, the approvals, and the target that the access reaches.</Sr>
          <DiagramEl m={{ ...base, slots: [{ open: true, mine: true }], target: { wide: false, names: [] }, names: { person: "person", link: "link", acc: "approval", target: "target" } }} />
          <h3>Target</h3>
          <ul class="lg-row">{part(<Grid wide form="bare" />, "whole cluster")}{part(<Grid wide={false} form="bare" />, "one namespace")}</ul>
          <h3>Link</h3>
          <ul class="lg-row">{part(<LinkWire used={false} name="" />, "not used")}{part(<LinkWire used name="" />, "used")}</ul>
          <h3>Approval</h3>
          <ul class="lg-row">
            {part(<span class="gate"><OpenSlot mine bare text={initialOf(who)} /></span>, "yours, open")}
            {part(<span class="gate"><span class="av is-open"><Icon name="person" /></span></span>, "another, open")}
            {part(<span class="gate"><Avatar p={who} state="done" /></span>, "given")}
          </ul>
          <h3>Access</h3>
          <ul class="lg-row">{part(line({ slots: [{ open: true, mine: true }] }), "waiting")}{part(line({ access: "live", slots: [{ p: who }] }), "live")}{part(line({ access: "cut", cut: "revoked", slots: [{ p: who }] }), "ended")}</ul>
          <h3>Agent</h3>
          <ul class="lg-row">{part(<Bot />, "asked")}{part(<Bot fetched />, "has access")}</ul>
          <h3>Risk</h3>
          <ul class="lg-row">{part(<Meter marks={[]} bare />, "none marked")}{part(<Meter marks={["exec"]} bare />, "medium")}{part(<Meter marks={["admin"]} bare />, "high")}</ul>
          <h3>Can do</h3>
          <ul class="lg-marks">{MARK_WORDS.map(([x, means, sign]) => <li><span class="lg-mark" aria-hidden="true"><Icon name={sign} /><b>{x}</b></span><Sr>{x + ": "}</Sr><span class="lg-w">{means}</span></li>)}</ul>
        </>}
      </div>
      {/* the way out is where the thumb is */}
      <div class="help-foot"><Btn id="help-close" class="primary" onClick={() => dialog.current?.close()}>Close</Btn></div>
    </dialog>
  );
}
