// Set up an access: what may the agent ask for. Limits have defaults, behind one control. What was chosen on the
// access to repeat is preselected; else what one press on Home would make.
import { useState } from "preact/hooks";
import { defaultSetup, makeLink } from "./actions";
import { Bar } from "./dock";
import { useMaking } from "./home";
import { Icon } from "./icons";
import { riskOf } from "./model";
import { Btn, EntBlock } from "./parts";
import { S, me } from "./state";
import { dur, parseDur } from "./time";

const RANGE = "From 1 to 20 times.";
const VALID = [["15m", "15 min"], ["1h", "1 h"], ["8h", "8 h"]] as const;
const RANK = { none: 0, raised: 1, high: 2 };
const clamp = (text: string): number => { const n = Math.round(Number(text)); return Number.isFinite(n) ? Math.min(20, Math.max(1, n)) : 1; };

export function Chooser() {
  // the least risky kind first: the list does not open with full control of the cluster
  const list = me().entitlements.slice().sort((a, b) => RANK[riskOf(a.marks)] - RANK[riskOf(b.marks)] || a.marks.length - b.marks.length || String(a.name).localeCompare(String(b.name)));
  const [form, setForm] = useState(() => { const again = S.prefill; S.prefill = null; return { ...(again || defaultSetup()), count: String((again || defaultSetup()).max_requests), again: !!again, open: false, err: "", range: RANGE }; });
  const set = (patch: Partial<typeof form>) => setForm((f) => ({ ...f, err: "", again: false, ...patch }));
  const n = clamp(form.count), making = useMaking("give"), asks = S.lists.need.length;
  const stepTo = (to: number, edge: string) => set({ count: String(to), range: edge ? `${edge} ${RANGE}` : RANGE });
  function submit(ev: Event): void {
    ev.preventDefault();
    if (making.busy) return;
    const entitlements = list.map((e) => e.name).filter((name) => form.entitlements.includes(name));
    if (!entitlements.length) {
      setForm((f) => ({ ...f, err: "Choose at least one." }));
      document.querySelector<HTMLElement>('#ents input[name="ent"]')?.focus();
      return;
    }
    set({ count: String(n) });
    makeLink({ entitlements, max_requests: n, valid: form.valid }, "give");
  }
  return (
    <>
      <div class="vhead">
        <a class="back" id="give-back" href="#now"><Icon name="back" /><span>Home</span></a>
        <a class="askn" id="give-asks" href="#now" hidden={!asks}>{asks === 1 ? "1 request needs you" : `${asks} requests need you`}</a>
      </div>
      <h1 class="vtitle" id="h-give" tabIndex={-1}>New link</h1>
      <form id="form-give" class="flow" noValidate onSubmit={submit}>
        {/* the limits say what they are without being opened */}
        <Btn id="limits-open" class="quiet limits-open" aria-expanded={form.open ? "true" : "false"} aria-controls="limits"
          onClick={() => {
            setForm((f) => ({ ...f, open: !f.open }));
            // what opened must be in sight, clear of the pinned button: no press may land on something that is half covered
            if (!form.open) setTimeout(() => document.getElementById("limits")?.scrollIntoView({ block: "nearest" }), 0);
          }}>
          <Icon name="link" /><span id="limits-sum" aria-label={`Limits of the link: ${n === 1 ? "an agent can ask 1 time" : `agents can ask ${n} times`}, within ${dur(parseDur(form.valid))}`}><span class="askn"><span class="asks-signs" aria-hidden="true">{n <= 6 ? Array.from({ length: n }, () => <span><Icon name="agent" /></span>) : <span><Icon name="agent" /></span>}</span><span class="asks-n">{n === 1 ? "1 request" : `${n} requests`}</span></span><span class="give-t"><Icon name="clock" />open {dur(parseDur(form.valid))}</span></span><Icon name="chev" />
        </Btn>
        <div id="limits" class="limits" hidden={!form.open}>
          <div class="field">
            <label for="nreq" id="nreq-label">Requests</label>
            <div class="stepper">
              <button type="button" class="btn step" id="nreq-less" aria-label="One time fewer" aria-disabled={n <= 1 ? "true" : undefined} onClick={() => stepTo(Math.max(1, n - 1), n - 1 <= 1 ? "1 is the least." : "")}><Icon name="minus" /></button>
              <input id="nreq" type="number" inputMode="numeric" min="1" max="20" step="1" value={form.count} onInput={(ev) => set({ count: ev.currentTarget.value })}
                onBlur={() => set({ count: String(n), range: form.count.trim() !== String(n) ? `Changed to ${n}. ${RANGE}` : RANGE })} />
              <button type="button" class="btn step" id="nreq-more" aria-label="One time more" aria-disabled={n >= 20 ? "true" : undefined} onClick={() => stepTo(Math.min(20, n + 1), n + 1 >= 20 ? "20 is the most." : "")}><Icon name="plus" /></button>
            </div>
            <p class="note" id="nreq-note" role="status">{form.range}</p>
          </div>
          <fieldset class="field">
            <legend>Link open for</legend>
            <div class="segs" id="valid">
              {VALID.map(([value, words]) => <label class="seg" key={value}><input type="radio" name="valid" value={value} checked={form.valid === value} onChange={() => set({ valid: value })} /><span>{words}</span></label>)}
            </div>
          </fieldset>
        </div>
        <fieldset id="fs-ents" aria-labelledby="h-give">
          <div id="ents" class="opts">
            {list.map((e) => (
              <label class="opt" key={e.name}>
                <input type="checkbox" name="ent" value={e.name} checked={form.entitlements.includes(e.name)}
                  onChange={(ev) => set({ entitlements: ev.currentTarget.checked ? [...form.entitlements, e.name] : form.entitlements.filter((x) => x !== e.name) })} />
                <span class="opt-box"><EntBlock e={e} /></span>
              </label>
            ))}
            {!list.length && <p class="empty-line">Your administrator has not let you approve anything, so you cannot give access.</p>}
          </div>
          <p class="field-err" id="ents-err" role="alert" hidden={!form.err}>{form.err}</p>
          <p class="flow-what" id="give-last" hidden={!form.again}>The same as that access. Change it if you need.</p>
        </fieldset>
        <Bar>
          {making.note("mklink-note")}
          {!form.entitlements.length && <p class="bar-hint" id="mklink-hint">Choose at least one kind of access above.</p>}
          <button type="submit" class="btn primary" id="mklink" aria-busy={making.busy ? "true" : undefined} aria-disabled={making.busy || !form.entitlements.length ? "true" : undefined}>{making.label || "Create link"}</button>
        </Bar>
      </form>
    </>
  );
}
