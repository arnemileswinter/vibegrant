// Messages: passing ones (toasts) and the standing condition when the lists cannot be updated. They sit right above
// what is pinned at the bottom of the view (its action bar, else the navigation): near the thumb, covering no control.
import type { ComponentChildren } from "preact";
import { refresh } from "./actions";
import { Ago } from "./icons";
import { Btn } from "./parts";
import { S, emit, kind, leaveToast, mineLink, shown, ui } from "./state";
import type { Toast } from "./state";

export const DOWN = {
  offline: ["Offline", "This device is offline."],
  server: ["No server", "The server is not reachable."],
  storage: ["No storage", "Storage (OpenBao) is not available."],
  other: ["Old data", "The lists could not be updated."],
} as const;

/** Whether the current view has an action bar pinned at its bottom. */
function hasBar(): boolean {
  if (S.view === "now" || S.view === "give") return true;
  if (S.view !== "request") return false;
  const x = shown();
  if (!x) return false;
  if (x.r) return kind(x.r) !== "past" || !!ui(x.r.id).result || mineLink(x.l);
  return x.stage === "ready" || mineLink(x.l);
}
const navAtBottom = (): boolean => { const nav = document.getElementById("nav"); return !!nav && nav.offsetParent !== null && getComputedStyle(nav).bottom === "0px"; };
/** Where the messages sit in this drawing of the tree. */
export const dockPlace = (): "bar" | "nav" | "free" => (S.phase !== "app" ? "free" : hasBar() ? "bar" : navAtBottom() ? "nav" : "free");

function ToastEl({ t }: { t: Toast }) {
  return (
    <div class={"toast" + (t.err ? " is-err" : "") + (t.go ? " has-act" : "") + (t.leaving ? " is-leaving" : "")}>
      <p>{t.text}</p>
      {t.go && <a class="btn" href={t.go} onClick={() => { S.toasts = S.toasts.filter((x) => x !== t); emit(); }}>{t.label}</a>}
      {(t.err || t.go) && <Btn aria-label={t.err ? undefined : "Close this message"} onClick={() => leaveToast(t)}>{t.err ? "OK" : "\u2715"}</Btn>}
    </div>
  );
}
/** The standing condition: what is missing, how old the data is, what still works. It pushes nothing: no control moves under a finger when it appears. */
function Condition() {
  const x = S.stale;
  if (!x) return null;
  const down = x.down || "other";
  return (
    <div class="toast cond">
      <p>
        <strong>{DOWN[down][1]} </strong>
        {S.lastOk ? <>You see data from <Ago t={S.lastOk} />. </> : "No data is loaded yet. "}
        {down === "storage" ? "Approving, denying and revoking will fail until it is back." : "Nothing can be approved, denied or revoked until it is back."}
        {" Active access keeps running. vibegrant tries again by itself."}
      </p>
      <Btn onClick={() => refresh({ manual: true })}>Try now</Btn>
    </div>
  );
}
export function Dock({ at }: { at: "bar" | "nav" | "free" }) {
  if (dockPlace() !== at) return null;
  return (
    <div id="dock" class={"dock" + (at === "free" ? " is-free" : "")}>
      <div id="alerts" role="alert">{S.toasts.filter((t) => t.err).map((t) => <ToastEl key={t.id} t={t} />)}<Condition /></div>
      <div id="toasts" role="status" aria-live="polite">{S.toasts.filter((t) => !t.err).map((t) => <ToastEl key={t.id} t={t} />)}</div>
    </div>
  );
}
/** The action bar of a view, pinned in reach of the thumb. `side`: the view is the list beside an access (wide screens). */
export function Bar({ home, side, children }: { home?: boolean; side?: boolean; children: ComponentChildren }) {
  return <div class={"bar" + (home ? " bar-home" : "")}>{children}{!side && <Dock at="bar" />}</div>;
}
/** After every drawing: the page keeps room for what is pinned, so nothing that is scrolled into view stays under it. */
export function measure(): void {
  const css = document.documentElement.style;
  const bars = [...document.querySelectorAll<HTMLElement>(".view:not([hidden]):not(.is-side) .bar")].filter((n) => n.offsetParent !== null);
  const set = (name: string, px: number) => { const v = `${Math.round(px)}px`; if (css.getPropertyValue(name) !== v) css.setProperty(name, v); };
  set("--bar-h", bars.length ? bars[bars.length - 1]!.getBoundingClientRect().height : 0);
  const cond = document.querySelector(".cond");
  set("--cond-h", cond ? cond.getBoundingClientRect().height + 8 : 0);
}
