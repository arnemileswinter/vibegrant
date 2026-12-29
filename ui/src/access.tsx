// One access, on one view, through its stages: link ready, the agent asked (the decision), waiting for others, live,
// ended. The view answers one question for its stage: do I approve it, what am I waiting for, how do I stop it, what
// happened. What a decision depends on is never behind a tap. The facts are a picture first: the head names what is
// asked, how long and how risky, with one pictogram per thing it can do; the diagram shows who asked through whose
// link, where it reaches, who approved and what state it is in; the agent's words hang on the agent.
import type { ComponentChildren } from "preact";
import { useEffect, useRef, useState } from "preact/hooks";
import { again, approve, arm, cancelApprove, closeLink, copyLink, done, keep, settle, shareLink, toggleEdit, toggleMore, toggleTip } from "./actions";
import { Bar } from "./dock";
import { Ago, Icon, Left, Ring } from "./icons";
import { clean, cutShort, kindRank, linkWord, keyText, nb, pastKey, pastWord, presets, riskOf, spanOf, whereText } from "./model";
import type { Kind, Link, Req } from "./model";
import { ArmBtn, Btn, ConfirmBox, DiagramEl, EndWord, EntBlock, FailLine, FreshIcon, MarksBig, Meter, NoteBox, Sr, Stamp, Words, ageOf, freshAge, useFocusKept } from "./parts";
import type { ArmLabels } from "./parts";
import { ReqRow, linkDiagram, reqDiagram } from "./rows";
import { endOf, endText, linkSay, reqSay } from "./say";
import { S, chosen, emit, entOf, handover, homeOf, isMe, isOpen, linkVm, lui, mineLink, stageTitle, titleOf, ui, waitingOn, who } from "./state";
import type { Access, Shown, Ui } from "./state";
import { at, clock, day, dur, durWords } from "./time";

const DENY: ArmLabels = { ask: "Deny", icon: "", q: "Deny this request? The agent gets no access.", keep: "Do not deny", yes: "Yes, deny" };
const DENY_MINE: ArmLabels = { ask: "Deny request", icon: "x", q: "Deny it for everyone? Your approval is dropped and nobody can approve it any more.", keep: "Do not deny", yes: "Yes, deny" };
const STOP: ArmLabels = { ask: "Stop access", icon: "revoke", q: "Stop this access now? The agent loses it at once.", keep: "Keep access", yes: "Yes, stop now" };
function closeLabels(id: string): ArmLabels {
  const n = waitingOn(id), waiting = n === 1 ? "1 waiting request" : `${n} waiting requests`;
  return {
    ask: "Close link", icon: "x", keep: "Keep link",
    q: n ? `Close this link? No agent can ask through it any more, and ${waiting} ${n === 1 ? "is" : "are"} refused.` : "Close this link? No agent can ask through it any more.",
    yes: n ? `Yes, close the link and refuse ${waiting}` : "Yes, close the link",
  };
}
const canShare = (): boolean => typeof navigator.share === "function" && window.matchMedia("(pointer: coarse)").matches;
const Fact = ({ label, children }: { label: string; children: ComponentChildren }) => <div class="fact"><dt>{label}</dt><dd>{children}</dd></div>;
const Word = ({ children }: { children: ComponentChildren }) => <span class="word">{children}</span>;
const MoreBtn = ({ id, u, isLink }: { id: string; u: Ui; isLink: boolean }) => (
  <div class="tk-more">
    <Btn class="quiet more-btn" aria-expanded={u.more ? "true" : "false"} aria-controls={u.more ? "m-" + id : undefined} onClick={() => toggleMore(id, isLink)} data-act="more" data-k="more">Details<Icon name="chev" /></Btn>
  </div>
);
/** What an action said back (a failure, "nothing was denied") is part of the page, right above the action, never inside the pinned bar: the bar keeps its size. */
const Said = ({ u }: { u: Ui }) => <>{u.kept && <p class="said" role="status">{u.kept}</p>}</>;

// ---------------------------------------------------------------- one request

/** Where a request is in its life, as a sequence: asked, approvals, access created, fetched, ends. Only facts the server holds are shown; what it does not record is said so. */
function Life({ r, kind, sel }: { r: Req; kind: Kind; sel: number }) {
  const step = (state: "done" | "now" | "next" | "end", label: string, ...detail: ComponentChildren[]) => <li class={"is-" + state}><span class="life-k">{label}</span><span>{detail}</span></li>;
  const l = S.links.find((x) => x.id === r.link);
  const by = (p: string | null | undefined): ComponentChildren => (p ? ["by ", <b class="word">{who(clean(p))}</b>] : "by a person");
  const got = r.approvals, times = r.approval_times, need = Math.max(r.quorum || 1, got.length);
  const out = [
    step("done", "Asked", clock(r.created), day(r.created), ", ",
      !l ? ["through a link ", <Word>{String(r.link || "").slice(0, 8)}</Word>]
        : isMe(l.created_by) ? ["through your link, made ", <Ago t={l.created} />]
          : ["through ", <b>{`${clean(l.created_by)}\u2019s link`}</b>, ", made ", <Ago t={l.created} />]),
    ...got.map((p, i) => step("done", `Approval ${i + 1} of ${need}`, <b class="word">{who(clean(p))}</b>, times[i] ? [", ", clock(times[i]!)] : null)),
  ];
  if (r.status === "pending") {
    for (let i = got.length; i < need; i++) out.push(step(i === got.length ? "now" : "next", `Approval ${i + 1} of ${need}`, i === got.length && !r.approved_by_me ? "waits for you" : "waits for another person"));
    out.push(step("next", "Then", `access for ${dur(sel || r.ttl_seconds)}; the agent fetches it one time`));
    return <ol class="life">{out}</ol>;
  }
  if (r.expires) {
    out.push(step("done", "Access", "created ", clock(r.expires - spanOf(r)), " for ", dur(spanOf(r)), cutShort(r) ? ` (approved: ${dur(r.ttl_seconds)}; OpenBao allows no longer)` : ""));
    if (kind === "live") out.push(step(r.delivered ? "done" : "now", "Agent", r.delivered ? "has fetched its access" : "has not fetched its access yet"), step("now", "Ends", at(r.expires)));
    else out.push(step(r.delivered ? "done" : "next", "Agent", r.delivered ? "fetched its access" : "never fetched its access"));
  }
  if (kind === "past") {
    const when = r.revoked_at ? [", ", at(r.revoked_at)] : "";
    out.push(r.status === "denied" ? (r.denied_reason === "link_revoked"
      ? step("end", "Denied", "because its link was closed ", by(r.denied_by), ". No access was given.")
      : step("end", "Denied", by(r.denied_by), ". No access was given. The time is not recorded."))
      : r.status === "revoked" ? step("end", "Stopped", by(r.revoked_by), when, r.expires ? `, before its end (${at(r.expires)}).` : ".")
        : r.status === "revoking" ? step("end", "Stopping", by(r.revoked_by), when, ". The agent is already cut off. Cleanup continues.")
          : r.expires ? step("end", "Expired", at(r.expires), ": it ran its full time.")
            : step("end", "Lapsed", at(r.created + 3600), ": nobody decided within 1 hour. No access was given."));
  }
  return <ol class="life">{out}</ol>;
}
/** Everything that is not needed for the decision at a glance, behind one disclosure: the picture in words, the life, the facts for an audit. */
function Details({ r, u, kind, sel }: { r: Req; u: Ui; kind: Kind; sel: number }) {
  const l = S.links.find((x) => x.id === r.link);
  const hand = kind === "ask" && mineLink(l) && !u.busy ? handover() : "";
  return (
    <div class="more" id={"m-" + r.id}>
      <Words say={[...reqSay(r, kind, kind === "ask" ? sel : 0), ...(hand ? [hand] : [])]} />
      <Life r={r} kind={kind} sel={sel} />
      <dl class="facts">
        {(String(r.reason || "").length > 220 || kind === "live" || kind === "past") && <Fact label="Agent said"><Sr>(not checked by vibegrant) </Sr><span class="says-full">{clean(r.reason)}</span></Fact>}
        <Fact label="Agent key"><span class="mono">{keyText(r.key_fingerprint)}</span><span class="sub">The same agent shows the same key. Compare it with what your agent printed.</span></Fact>
        {r.service_account && <Fact label="Runs as"><Word>{clean(r.service_account)}</Word><span class="sub">The Kubernetes service account made for this access.</span></Fact>}
        {l && <Fact label="Link">Made {at(l.created)} by <b class="word">{who(clean(l.created_by))}</b>. Offers <Word>{l.entitlements.map(clean).join(", ")}</Word>{`. ${l.used} of ${l.max_requests} requests used. `}<a href={"#l=" + l.id}>{isOpen(linkVm(l)) ? "Open the link" : "All requests through it"}</a></Fact>}
        {r.status === "pending" && <Fact label="Lapses">{at(r.created + 3600)}<span class="sub">A request that nobody decides ends after 1 hour.</span></Fact>}
        <Fact label="Request"><Word>{r.id}</Word></Fact>
      </dl>
    </div>
  );
}
/** How an access ended: the loudest thing on an ended view, where the time was, with who did it and when where the server knows. */
function End({ r, u }: { r: Req; u: Ui }) {
  const { p, when } = endOf(r, at), other = p && !isMe(p) ? p : null;
  return (
    <div class="tk-time end result" role="status" tabIndex={-1} data-k="result">
      <EndWord s={pastKey(r)} word={pastWord(r)} age={freshAge(u, r.status)} />{" "}
      {(when || other) && <p class="end-by" aria-hidden="true">{other && <span data-x="1">{clean(other)}</span>} {when && <span data-x="1">{when}</span>}</p>}
      <Sr>{" " + endText(r)}</Sr>
    </div>
  );
}
function RequestCard({ r, kind, l }: { r: Req; kind: Kind; l: Link | null }) {
  const id = r.id, u = ui(id), sel = chosen(r, u), level = riskOf(r.marks);
  const busy = u.busy && u.busy.what === "approve" ? u.busy.phase : null;
  const canEdit = kind === "ask" && !busy && presets(r.ttl_seconds).length > 1;
  let time: ComponentChildren, extra: ComponentChildren = null;
  if (kind === "ask") {
    // the time is the large numeral with its ring; where a shorter time can be chosen, it is the control for that
    const fig = [<Ring frac={sel / r.ttl_seconds} />, sel < r.ttl_seconds && [<s class="time-was" data-x="1">{dur(r.ttl_seconds)}</s>, " "], <span class="time-fig" data-x="1">{dur(sel)}</span>];
    time = (
      <div class="tk-time">
        {canEdit
          ? <button type="button" class="time-edit" id={"g-" + id} aria-expanded={u.edit ? "true" : "false"} aria-controls={u.edit ? "p-" + id : undefined} aria-disabled={u.arm ? "true" : undefined}
              aria-label={`For ${durWords(sel)}${sel < r.ttl_seconds ? `, shorter than the ${durWords(r.ttl_seconds)} asked` : ", as asked"}. Change the time`}
              onClick={() => { if (!u.arm) toggleEdit(id); }} data-act="edit" data-k="edit">{fig}<Icon name="chev" /></button>
          : <span class="time-line time-set" id={"g-" + id}><Sr>for </Sr>{fig}</span>}
      </div>
    );
    // the choices open under the time: the pressed control stays where it is
    if (u.edit && canEdit && !u.arm) {
      extra = (
        <fieldset class="presets" id={"p-" + id}>
          <legend class="vh">Approve for how long?</legend>
          <div class="segs">
            {presets(r.ttl_seconds).map((t) => (
              <label class="seg" key={t}>
                <input type="radio" name={"ttl-" + id} value={t} checked={t === sel} aria-label={durWords(t) + (t === r.ttl_seconds ? ", as asked" : "")} onChange={() => { u.ttl = t; emit(); }} data-k={"ttl-" + t} />
                <span data-x="1">{dur(t)}</span>
              </label>
            ))}
          </div>
        </fieldset>
      );
    }
  } else if (kind === "mine") {
    time = <div class="tk-time"><span class="time-line"><Sr>for </Sr><Ring /><span class="time-fig" data-x="1">{dur(r.ttl_seconds)}</span></span></div>;
  } else if (kind === "live") {
    const end = r.expires as number;
    time = (
      <div class="tk-time">
        <span class="time-line"><Ring until={end} total={spanOf(r)} /><Left class="time-fig" until={end} /></span>
        <span class="time-cap closes"><Sr>left, until </Sr><Icon name="closes" /><span data-x="1">{clock(end)}</span></span>
      </div>
    );
  } else time = <End r={r} u={u} />;

  // the one action of the stage, pinned in reach of the thumb: one row
  const back = u.result ? <Btn key="done" class="primary" onClick={done} data-act="done" data-k="done">Done</Btn> : null;
  const need = (r.quorum || 1) - r.approvals.length;
  const two = (what: "deny" | "revoke", labels: ArmLabels) => ({
    q: <ConfirmBox u={u} what={what} labels={labels} onKeep={() => keep(id, false)} onYes={() => settle(id, what)} />,
    btn: <ArmBtn u={u} what={what} labels={labels} onArm={() => arm(id, false, what)} />,
  });
  let bar: ComponentChildren = null;
  if (kind === "ask") {
    const deny = two("deny", DENY);
    // a screen reader hears the whole grant with the button: what, where, how long, when it starts
    const starts = need > 1 ? `Starts after ${need - 1 === 1 ? "1 more approval" : `${need - 1} more approvals`}.` : r.approvals.length ? "Starts at once: yours is the last approval." : "Starts at once.";
    bar = (
      <>
        {deny.q}
        <p class="vh" id={"n-" + id}>{starts}</p>
        <div class="tk-go">
          {busy ? <Btn key="arm" off={busy === "send" || busy === "cancelling"} onClick={() => cancelApprove(id)} data-act="cancel" data-k="arm">Cancel</Btn> : deny.btn}
          <Btn key="approve" class="primary approve" aria-describedby={`t-r w-${id} g-${id} n-${id}`} busy={!!busy} off={!!busy || !!u.arm} onClick={() => approve(id)} data-act="approve" data-k="approve" data-level={level}>
            {busy ? (busy === "prepare" ? "Preparing" : busy === "passkey" ? "Waiting for your passkey" : busy === "cancelling" ? "Cancelling" : "Creating access") : [<Icon name="check" />, "Approve"]}
          </Btn>
        </div>
      </>
    );
  } else if (kind === "mine") {
    const deny = two("deny", DENY_MINE);
    bar = <>{deny.q}<p class="vh" role="status">You approved. No access yet.</p><div class="tk-go">{deny.btn}{back}</div></>;
  } else if (kind === "live") {
    const stop = two("revoke", STOP);
    bar = <>{stop.q}<div class="tk-go">{stop.btn}{back}</div></>;
  } else if (back) bar = back;
  // repeat use: the same settings again, one press and the passkey away
  else if (l && mineLink(l)) bar = <Btn class="primary" onClick={() => again(l.id)} data-act="again" data-k="again"><Icon name="link" />New link</Btn>;

  return (
    <>
      {/* when the head has scrolled away, the name, the risk and the time stay in sight at the point of action */}
      <div class="tk-slim" aria-hidden="true"><div data-level={level}><b>{clean(r.entitlement)}</b><Meter marks={r.marks} />{(kind === "ask" || kind === "mine") && <span class="slim-t">{dur(kind === "ask" ? sel : r.ttl_seconds)}</span>}</div></div>
      {/* the head: what is asked. Its name, the catalogue's own short description, how long, how risky, and what it can do */}
      <div class="tk-top" data-level={level}>
        <div class="tk-head">
          <div class="tk-id">
            <h2 class={"tk-what" + nb(r.entitlement)} id="t-r" data-x="1">{clean(r.entitlement)}</h2>{" "}
            {r.description ? <p class="tk-desc" id={"d-" + id} data-x="1">{clean(r.description)}</p> : <p class="tk-desc" id={"d-" + id}>Not in the catalogue any more</p>}
            <span class="vh" id={"w-" + id}>{whereText(r)}. </span>
          </div>
          {time}
        </div>
        {extra}
        <div class="tk-risk"><Meter marks={r.marks} /><MarksBig marks={r.marks} u={u} onTip={(x) => toggleTip(id, x)} /></div>
      </div>
      {kind !== "past" && u.result && (
        <div class="result" role="status" tabIndex={-1} data-k="result">
          <Stamp s={u.result.kind} word={u.result.word} age={ageOf(u.result.at, 700)} pending={!!u.result.pending} />
          {u.result.text && <p>{u.result.text}</p>}
        </div>
      )}
      <DiagramEl m={reqDiagram(r, kind, false, kind === "ask" ? sel : 0)} />
      {/* the agent's own words hang on the agent as a speech bubble. Dashed, and marked: nobody checked them. Once the
          decision is made they are with the other facts for an audit, behind Details */}
      {(kind === "ask" || kind === "mine") && (
        <div class="bubble"><Sr>The agent says (not checked by vibegrant): </Sr><blockquote class="is-clamped" data-x="1">{clean(r.reason)}</blockquote><span class="unsure" aria-hidden="true">not checked</span></div>
      )}
      <MoreBtn id={id} u={u} isLink={false} />
      {u.more && <Details r={r} u={u} kind={kind} sel={sel} />}
      {kind === "ask" && S.minting && (
        <p class="fail-line" id={"m-" + id} role="status">
          <strong>Creating access last failed <Ago t={S.minting.last_failed || S.minting.failing_since} />. </strong>The cluster did not accept OpenBao's sign-in. Approving tries again: it works if your administrator has repaired that since, and fails again if not.
        </p>
      )}
      <FailLine note={u.note} />
      {kind === "ask" && u.note && u.note.where !== "minor" && <NoteBox class="note said" role="alert" note={u.note} />}
      <Said u={u} />
      {bar && <Bar>{bar}</Bar>}
    </>
  );
}

// ---------------------------------------------------------------- a link: before any agent asked, and after it ended

/**
 * What a link lets an agent ask for: the offered kinds, each in the signs of a set-up row (name and risk meter, the
 * longest time, where it reaches, what it can do, the approvals it needs), and how many asks are left: one small sign
 * per ask that the link allows, filled when it was used. More than eight: a numeral and one sign.
 */
function Offers({ l, open }: { l: Link; open: boolean }) {
  const left = Math.max(0, l.max_requests - l.used), n = (k: number) => (k === 1 ? "1 ask" : `${k} asks`);
  const kinds = l.entitlements.slice().sort((a, b) => kindRank(entOf(a)) - kindRank(entOf(b)) || String(a).localeCompare(String(b)));
  return (
    <div class="offers">
      <p class="asks-left">
        <span class="asks-signs" aria-hidden="true">
          {l.max_requests <= 8 ? Array.from({ length: l.max_requests }, (_, i) => <span class={i < l.used ? "is-used" : undefined}><Icon name="agent" /></span>) : [<b data-x="1">{String(left)}</b>, <span><Icon name="agent" /></span>]}
        </span>
        <Sr>{open ? `${n(left)} left of ${l.max_requests}. The agent can ask for:` : `${n(l.used)} came. The link offered:`}</Sr>
      </p>
      <ul class="offer-list">{kinds.map((name) => { const e = entOf(name); return <li class="offer">{e ? <EntBlock e={e} /> : <span class="ent-name" data-x="1">{clean(name)}</span>}</li>; })}</ul>
    </div>
  );
}
/** The head is the link, not one kind. */
function LinkCard({ a }: { a: Access }) {
  const l = a.l, id = l.id, u = lui(id), own = mineLink(l), open = isOpen(l);
  const word = linkWord(l), key = word === "Closed" ? "closed" : word === "Used up" ? "used" : "expired";
  const url = own && open ? S.issued.get(id) : undefined;
  const share = canShare(), labels = closeLabels(id);
  const newLink = (cls: string, sign: boolean) => <Btn key="again" class={cls} off={open && !!u.arm} onClick={() => again(id)} data-act="again" data-k="again">{sign && <Icon name="link" />}New link</Btn>;
  return (
    <>
      <div class="tk-top">
        <div class="tk-head">
          <div class="tk-id"><h2 class="tk-what tk-link" id="t-r"><Icon name="link" />Link<Sr>{` for ${l.entitlements.map(clean).join(", ")}`}</Sr></h2></div>
          {open
            ? <div class="tk-time"><span class="time-line closes"><Icon name="closes" /><Sr>closes </Sr><span class="time-fig time-fig-s" data-x="1">{clock(l.expires)}</span></span></div>
            : <div class="tk-time end result" role="status" tabIndex={-1} data-k="result"><EndWord s={key} word={word} age={freshAge(u, "closed")} />{" "}{key === "expired" && <p class="end-by" aria-hidden="true"><span data-x="1">{at(l.expires)}</span></p>}</div>}
        </div>
      </div>
      <DiagramEl m={linkDiagram(l, false)} />
      {open && <p class="vh wait-line" role="status">{l.used ? "Waiting for the next agent to use this link." : "Waiting for an agent to use this link."}</p>}
      {/* the link, shown one time; what to do with it as three signs: the link, onto the clipboard, to the agent */}
      {open && url && (
        <div class="linkbox">
          <p class="once"><Icon name="eye-off" />Shown once</p>
          <textarea id="link-url" class="mono link-url" readOnly rows={3} spellcheck={false} aria-label="The link. Shown only here, this one time: copy it and give it to your agent" value={url} data-k="url" data-x="1" />
          <p class="hand-steps" aria-hidden="true"><span><Icon name="link" /></span><Icon name="arrow" /><span><Icon name="clipboard" /></span><Icon name="arrow" /><span><Icon name="robot" /></span></p>
        </div>
      )}
      {open && !url && own && <p class="once once-gone"><Icon name="eye-off" />Not shown again</p>}
      <Offers l={l} open={open} />
      <MoreBtn id={id} u={u} isLink />
      {u.more && <div class="more" id={"m-" + id}><Words say={linkSay(l)} /></div>}
      {a.reqs.length > 0 && (
        <div class="thru">
          <h3 class="sec-h">Requests</h3>
          <div class="stack stack-rows">{a.reqs.map((r) => <div key={r.id} class="slip" data-form="row"><ReqRow r={r} plain /></div>)}</div>
        </div>
      )}
      <FailLine note={u.note} />
      {u.note && u.note.where === "copy" && <NoteBox class="note said" note={u.note} />}
      <Said u={u} />
      {open ? (
        <Bar>
          <ConfirmBox u={u} what="close" labels={labels} onKeep={() => keep(id, true)} onYes={() => closeLink(id)} />
          <div class="tk-go">
            <ArmBtn u={u} what="close" labels={labels} onArm={() => arm(id, true, "close")} />
            {url && <Btn key="copy" class={(share ? "" : "primary") + (u.copied ? " is-done" : "")} off={!!u.arm} onClick={() => copyLink(id)} data-act="copy" data-k="copy">
              {u.copied ? <FreshIcon name="check" age={freshAge(u, "copied")} /> : <Icon name="copy" />}{u.copied ? "Copied" : share ? "Copy" : "Copy link"}
            </Btn>}
            {url && share && <Btn key="share" class="primary" off={!!u.arm} onClick={() => shareLink(id)} data-act="share" data-k="share">Share link</Btn>}
            {own && !url && newLink("", false)}
          </div>
        </Bar>
      ) : own && <Bar>{newLink("primary", true)}</Bar>}
    </>
  );
}

// ---------------------------------------------------------------- the view

/** When most of the head (name, risk) has scrolled away, a slim line with the name and the risk stays in sight. */
function useHeadOut(key: string | null): [(n: HTMLElement | null) => void, boolean] {
  const box = useRef<HTMLElement | null>(null);
  const [out, setOut] = useState(false);
  useEffect(() => {
    setOut(false);
    const top = box.current?.querySelector(".tk-top");
    if (!top || !("IntersectionObserver" in window)) return;
    const watch = new IntersectionObserver(([e]) => setOut(!!e && e.intersectionRatio < 0.2), { rootMargin: "-48px 0px 0px 0px", threshold: [0, 0.2, 0.5] });
    watch.observe(top);
    return () => watch.disconnect();
  }, [key]);
  return [(n) => { box.current = n; }, out];
}
export function AccessView({ x }: { x: Shown | null }) {
  const [box, headOut] = useHeadOut(x ? x.key + x.stage : null);
  useFocusKept("req", S.moved ? "#h-request" : null);
  const back = homeOf(x), others = S.lists.need.filter((r) => r.id !== (x && x.key)).length;
  const gone = !x && !S.seeking && S.loaded; // while the lists are loading for this very access, nothing says that it is missing
  return (
    <>
      <div class="vhead">
        <a class="back" id="req-back" href={"#" + back}><Icon name="back" /><span id="req-back-t">{titleOf(back)}</span></a>
        <a class="asks" id="req-asks" href="#now" hidden={!others}>{others === 1 ? "1 request needs you" : `${others} requests need you`}</a>
      </div>
      <h1 class="vh" id="h-request" tabIndex={-1}>{x ? stageTitle(x) : "Access"}</h1>
      <article id="req" class="ticket" ref={box} hidden={gone} data-id={x ? (x.r ? x.r.id : x.l!.id) : undefined} aria-labelledby={x ? "t-r" : undefined} data-headout={headOut ? "true" : undefined}>
        {x && (x.r ? <RequestCard key={x.r.id} r={x.r} kind={x.stage as Kind} l={x.l} /> : <LinkCard key={x.l!.id} a={x.a as Access} />)}
      </article>
      <div id="req-none" class="empty" hidden={!gone}>
        <p class="empty-line" id="req-none-line">{S.access ? "This link is not in your list. Links are removed 7 days after they end." : "This request is not in your list. It was removed after 7 days, or it is for a kind of access that you cannot approve."}</p>
        <a class="btn" href="#now">Go to Home</a>
      </div>
    </>
  );
}
