// Signed out: sign in with a passkey, or set up this device with a one-time code from the administrator.
import { useEffect, useRef, useState } from "preact/hooks";
import { enter, errNote, rememberName, saveSteps, storedName } from "./actions";
import { codeOf, explain, server } from "./api";
import { Btn, NoteBox } from "./parts";
import { S } from "./state";
import type { Note } from "./state";
import { assertPasskey, cancelCeremony, createPasskey } from "./webauthn";

/** What a form's button says while it works, what stands under it (what it waits for, with Cancel; or why it failed), and which fields are marked. */
interface Progress { busy: string; waits: string; note: Note | null; bad: string[] }
const REST: Progress = { busy: "", waits: "", note: null, bad: [] };
// `autocorrect` is a true-or-false property of the element. Preact sets the property, where the text "off" would mean
// "on"; its types know only the text form, hence the cast.
const FIELD = { autocapitalize: "none", autocorrect: false as unknown as string, spellcheck: false, required: true } as const;

export function SignIn() {
  const [enrol, setEnrol] = useState(false);
  const [name, setName] = useState(storedName);
  const [code, setCode] = useState("");
  const [p, setP] = useState(REST);
  const fields = { name: useRef<HTMLInputElement>(null), ename: useRef<HTMLInputElement>(null), code: useRef<HTMLInputElement>(null), login: useRef<HTMLButtonElement>(null) };
  const at = (field: "name" | "ename" | "code" | "login") => { setTimeout(() => fields[field].current?.focus(), 0); };
  const fail = (note: Note, bad: string[] = []) => setP({ ...REST, note, bad });
  // a message leads here (signed out, the sign-in ended, a notification): the focus is where the person goes on
  useEffect(() => { if (S.flash) at(name ? "login" : "name"); }, [S.flash]);

  async function signIn(ev: Event): Promise<void> {
    ev.preventDefault();
    if (p.busy) return;
    const who = name.trim();
    if (!who) { fail({ kind: "err", lead: "Your name is missing.", text: "Type the name your administrator gave you." }, ["name"]); at("name"); return; }
    setP({ ...REST, busy: "Preparing" });
    try {
      const s = await server.loginStart(who);
      setP({ ...REST, busy: "Waiting for your passkey", waits: "Your device asks for your fingerprint, face or PIN." });
      const credential = await assertPasskey(s);
      setP({ ...REST, busy: "Signing in" });
      await server.loginFinish(s.ceremony, credential);
      rememberName(who);
      await enter();
    } catch (e) {
      const c = codeOf(e);
      // The server does not say whether a name exists: a wrong name and a failed check look the same, on purpose.
      if (c === "passkey_not_done" || c === "passkey_failed" || c === "forbidden") fail({ kind: "err", lead: "Not signed in.", code: c, raw: (e as Error).message, text: `The passkey check for \u201c${who}\u201d did not finish, or this device has no passkey for that name. Check the name (capital letters count) and try again. New on this device? Use \u201cSet up with a code\u201d.` });
      else fail(errNote("Not signed in.", e, ""));
    }
  }
  async function setUp(ev: Event): Promise<void> {
    ev.preventDefault();
    if (p.busy) return;
    const who = name.trim(), c = code.trim();
    if (!who || !c) {
      fail({ kind: "err", lead: !who ? "Your name is missing." : "The code is missing.", text: "Type your name and the one-time code from your administrator." }, [...(who ? [] : ["ename"]), ...(c ? [] : ["code"])]);
      at(!who ? "ename" : "code");
      return;
    }
    setP({ ...REST, busy: "Checking the code" });
    let started = false;
    try {
      const s = await server.enrolStart(who, c);
      started = true;
      setP({ ...REST, busy: "Waiting for your device", waits: "Your device asks you to create a passkey for vibegrant." });
      const credential = await createPasskey(s);
      setP({ ...REST, busy: "Saving the passkey" });
      await server.enrolFinish(s.ceremony, credential);
      rememberName(who);
      saveSteps({ fresh: true }, who);
      await enter("Your passkey is created. You are signed in.");
    } catch (e) {
      if (codeOf(e) === "forbidden" && !started) {
        const cap = /[A-Z]/.test(who);
        fail({ kind: "err", lead: "Not set up.", raw: (e as Error).message, text: cap ? `Names are matched exactly. Try \u201c${who.toLowerCase()}\u201d with small letters. Your code is still valid.` : "The name or the code is not right. Type both exactly as your administrator gave them. Your code is still valid." }, cap ? ["ename"] : []);
        setTimeout(() => { const f = cap ? fields.ename.current : fields.code.current; f?.focus(); f?.select(); }, 0);
      } else if (started) {
        const x = explain(e, "");
        fail({ kind: "err", lead: "No passkey was created.", raw: x.raw, text: `${x.text} The code is used up now: ask your administrator for a new one.`.trim() });
      } else fail(errNote("Not set up.", e, "Your code is still good."));
    }
  }
  const input = (id: "name" | "ename" | "code", value: string, set: (v: string) => void, autocomplete: string) => (
    <input id={id} ref={fields[id]} name={id === "code" ? "code" : "username"} type="text" autocomplete={autocomplete} {...FIELD} class={p.bad.includes(id) ? "is-bad" : undefined} value={value}
      onInput={(ev) => { set(ev.currentTarget.value); if (p.note && !p.busy) setP(REST); }} />
  );
  const button = (id: string, label: string) => <button type="submit" class="btn primary" id={id} ref={id === "login" ? fields.login : undefined} aria-busy={p.busy ? "true" : undefined} aria-disabled={p.busy ? "true" : undefined}>{p.busy || label}</button>;
  const note = (id: string) => <NoteBox id={id} note={p.note}>{p.waits && [<p>{p.waits}</p>, <Btn onClick={cancelCeremony}>Cancel</Btn>]}</NoteBox>;
  const label = "Your name, exactly as your administrator wrote it";
  // proximity: what is wrong with a field stands at the field, not under the button
  const errAbove = !!p.note && p.note.kind === "err" && !p.waits && p.bad.length > 0;
  return (
    <section id="signin" class="door">
      <h1 id="door-title">{enrol ? "Set up this device" : "Sign in"}</h1>
      <p class="lede" id="door-lede" hidden={enrol}>Approve short-lived cluster access for your AI agents.</p>
      <p id="signin-flash" class="flash" role="status" hidden={!S.flash}>{S.flash}</p>
      {!enrol && !storedName() && <p class="first-time" id="first-time"><span>First time on this device?</span><Btn id="to-enrol-top" onClick={() => { setEnrol(true); setP(REST); at(name ? "code" : "ename"); }}>Set up with a code</Btn></p>}
      <form id="form-login" noValidate hidden={enrol} onSubmit={signIn}>
        <label for="name">{label}</label>
        {input("name", name, setName, "username webauthn")}
        {errAbove && note("login-note")}
        {button("login", "Sign in with passkey")}
        {!errAbove && note("login-note")}
        <div class="alt" hidden={!storedName()}><p>No passkey on this device?</p><Btn id="to-enrol" onClick={() => { setEnrol(true); setP(REST); at(name ? "code" : "ename"); }}>Set up with a code</Btn></div>
      </form>
      <form id="form-enrol" noValidate hidden={!enrol} onSubmit={setUp}>
        <p class="lede">Your administrator gave you a one-time code. With it you create a passkey: your fingerprint, face or screen lock.</p>
        <label for="ename">{label}</label>
        {input("ename", name, setName, "username")}
        <label for="code">One-time code</label>
        {input("code", code, setCode, "one-time-code")}
        {errAbove && note("enrol-note")}
        {button("enrol", "Create passkey")}
        {!errAbove && note("enrol-note")}
        <div class="alt"><p>Already set up?</p><Btn id="to-login" onClick={() => { setEnrol(false); setP(REST); at("name"); }}>Back to sign in</Btn></div>
      </form>
    </section>
  );
}
