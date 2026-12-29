// The signs: one grid (16), one stroke (1.5), currentColor. All decoration: the text next to a sign, or the control's
// name, says what it means.
import { useEffect, useState } from "preact/hooks";
import { agoText, leftText, now } from "./time";

const CIRCLE = "M8 2.5a5.5 5.5 0 1 0 0 11 5.5 5.5 0 0 0 0-11z";
const BELL = ["M3.5 11.5h9l-1.2-1.8V7a3.3 3.3 0 0 0-6.6 0v2.7z", "M6.8 13.5h2.4"];
const EYE = "M1.8 8s2.3-4 6.2-4 6.2 4 6.2 4-2.3 4-6.2 4-6.2-4-6.2-4z";
/** A string is a stroked path; { f } is a filled one. */
type Path = string | { f: string };
const ICONS = {
  plus: ["M8 3.5v9", "M3.5 8h9"],
  minus: ["M3.5 8h9"],
  link: ["M6.75 9.25l2.5-2.5", "M7.5 4.75 9 3.25a2.65 2.65 0 0 1 3.75 3.75L11.25 8.5", "M8.5 11.25 7 12.75a2.65 2.65 0 0 1-3.75-3.75L4.75 7.5"],
  settings: ["M2 5h6.5", "M11.5 5H14", "M2 11h2.5", "M7.5 11H14", "M8.5 5a1.5 1.5 0 1 0 3 0 1.5 1.5 0 1 0-3 0z", "M4.5 11a1.5 1.5 0 1 0 3 0 1.5 1.5 0 1 0-3 0z"],
  wait: ["M4 2.5h8", "M4 13.5h8", "M5 2.5v2.2L8 8l3-3.3V2.5", "M5 13.5v-2.2L8 8l3 3.3v2.2"],
  live: [{ f: "M8 5.5a2.5 2.5 0 1 0 0 5 2.5 2.5 0 0 0 0-5z" }, "M4.1 4.1a5.5 5.5 0 0 0 0 7.8", "M11.9 4.1a5.5 5.5 0 0 1 0 7.8"],
  clock: [CIRCLE, "M8 5v3.2l2.2 1.3"],
  check: ["M3 8.5l3.2 3.2L13 4.8"],
  x: ["M4 4l8 8", "M12 4l-8 8"],
  revoke: [CIRCLE, "M4.2 4.2l7.6 7.6"],
  exec: ["M2.5 3.5h11v9h-11z", "M5 6.5l2 1.75-2 1.75", "M8.5 10h2.5"],
  writes: ["M3 13l.6-3.1 7-7 2.5 2.5-7 7z", "M9.2 4.3l2.5 2.5"],
  secrets: ["M5.25 8a2.75 2.75 0 1 0 0 5.5 2.75 2.75 0 0 0 0-5.5z", "M7.2 8.8l5.8-5.8", "M11 5l1.5 1.5", "M9.5 6.5l1 1"],
  admin: ["M2.5 12.5h11", "M2.5 12.5 2 5l3.5 3L8 3.5 10.5 8 14 5l-.5 7.5"],
  node: ["M2.5 3h11v4h-11z", "M2.5 9h11v4h-11z", "M4.5 5H6", "M4.5 11H6"],
  mark: ["M8 2.5l6 11H2z", "M8 6.5v3.5", "M8 11.5v.6"],
  bell: BELL,
  "bell-off": [...BELL, "M3 3l10 10"],
  copy: ["M5.5 5.5h8v8h-8z", "M10.5 5.5v-3h-8v8h3"],
  chev: ["M4 6l4 4 4-4"],
  back: ["M10 3.5 5.5 8l4.5 4.5"],
  agent: ["M2.5 3h11v7.5H8l-3 2.5v-2.5H2.5z"],
  person: ["M8 8.2a2.8 2.8 0 1 0 0-5.6 2.8 2.8 0 0 0 0 5.6z", "M2.8 13.5c.5-2.4 2.4-3.6 5.2-3.6s4.7 1.2 5.2 3.6"],
  eye: [EYE, "M8 6.3a1.7 1.7 0 1 0 0 3.4 1.7 1.7 0 0 0 0-3.4z"],
  robot: ["M3.5 5.5h9v7.5h-9z", "M8 5.5V3.2", { f: "M8 1.6a1.1 1.1 0 1 0 0 2.2 1.1 1.1 0 0 0 0-2.2z" }, { f: "M5.4 8.6a1 1 0 1 0 2 0 1 1 0 1 0-2 0z" }, { f: "M8.6 8.6a1 1 0 1 0 2 0 1 1 0 1 0-2 0z" }, "M6.2 11h3.6", "M1.8 8v2.5", "M14.2 8v2.5"],
  filter: ["M2 3.5h12L9.5 8.6v3.6l-3 1.3V8.6z"],
  closes: ["M2 8h8.5", "M7.5 4.8 10.7 8l-3.2 3.2", "M13.5 3v10"],
  choose: ["M2.5 4.3l1.4 1.4L6.3 3", "M8.5 4.5h5", "M2.5 10.8l1.4 1.4 2.4-2.7", "M8.5 11h5"],
  clipboard: ["M4 3.5h8v10H4z", "M6 3.5v-1.2h4v1.2", "M6 7.5l1.4 1.4L10 6.4"],
  arrow: ["M2.5 8h11", "M9.5 4 13.5 8l-4 4"],
  "eye-off": [EYE, "M3 3l10 10"],
} satisfies Record<string, Path[]>;
export type IconName = keyof typeof ICONS;
/** The sign of a risk mark; a mark that this app does not know gets the general warning sign. */
export const markIcon = (mark: string): IconName => (["admin", "secrets", "node", "exec", "writes"].includes(mark) ? mark as IconName : "mark");

export function Icon({ name, class: cls, style }: { name: IconName; class?: string; style?: Record<string, string> }) {
  return (
    <svg viewBox="0 0 16 16" class={"ic" + (cls ? " " + cls : "")} style={style} aria-hidden="true" focusable="false">
      {(ICONS[name] as Path[]).map((p) => (typeof p === "string"
        ? <path d={p} fill="none" stroke="currentColor" stroke-width="1.5" />
        : <path d={p.f} fill="currentColor" />))}
    </svg>
  );
}

// ---------------------------------------------------------------- what follows the clock

const ticking = new Set<() => void>();
setInterval(() => { if (!document.hidden) for (const f of ticking) f(); }, 1000);
/** Draws the component again every second while the page is visible. */
function useTick(): void {
  const [, set] = useState(0);
  useEffect(() => { const f = () => set((n) => n + 1); ticking.add(f); return () => { ticking.delete(f); }; }, []);
}
/** "20 s ago", following the clock. */
export function Ago({ t }: { t: number }) { useTick(); return <span data-ago={t}>{agoText(t)}</span>; }
/** The time left until `until`, following the clock. */
export function Left({ until, class: cls }: { until: number; class?: string }) { useTick(); return <span class={cls} data-x="1" data-until={until}>{leftText(until - now())}</span>; }

const RING = 2 * Math.PI * 6;
const ringDash = (frac: number): string => `${(Math.max(0, Math.min(1, frac)) * RING).toFixed(1)} ${RING.toFixed(1)}`;
/** Time as a ring: the filled part is the share of the time. With `until` it drains by itself. The hands inside: it is a time, not a choice. */
export function Ring({ frac = 1, until, total }: { frac?: number; until?: number; total?: number }) {
  return until ? <Draining until={until} total={total || 1} /> : <RingOf share={frac} />;
}
function Draining({ until, total }: { until: number; total: number }) { useTick(); return <RingOf share={(until - now()) / total} until={until} />; }
function RingOf({ share, until }: { share: number; until?: number }) {
  return (
    <svg viewBox="0 0 16 16" class="ring" aria-hidden="true" focusable="false">
      <circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" stroke-width="2" class="ring-track" />
      <circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" stroke-width="2" transform="rotate(-90 8 8)" stroke-dasharray={ringDash(share)} data-until={until} />
      <path d="M8 5.4V8l1.7 1.2" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" class="ring-hands" />
    </svg>
  );
}
