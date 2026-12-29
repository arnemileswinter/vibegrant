// Time: one format (the device's own), relative when recent. Seconds since the epoch, on the server's clock.

const reduced = window.matchMedia("(prefers-reduced-motion: reduce)");
/** The person asked for reduced motion: nothing animates, and no seconds tick. */
export const calm = (): boolean => reduced.matches;

let skew = 0; // server clock minus this device's clock, in ms (from the Date header)
export const now = (): number => Math.floor((Date.now() + skew) / 1000);
/** Follows the server's clock from the Date header of an answer. */
export function heard(date: string | null): void {
  const t = Date.parse(date || "");
  if (Number.isNaN(t)) return;
  const s = t + 500 - Date.now();
  if (Math.abs(s - skew) > 2000) skew = s;
}

const parts = (s: number): [number, number, number, number] => [Math.floor(s / 86400), Math.floor((s % 86400) / 3600), Math.floor((s % 3600) / 60), s % 60];
export function dur(secs: number): string {
  const s = Math.max(0, Math.round(secs));
  const [d, h, m, sec] = parts(s);
  const out: string[] = [];
  if (d) out.push(`${d}\u00a0d`);
  if (h) out.push(`${h}\u00a0h`);
  if (m) out.push(`${m}\u00a0min`);
  if (sec && s < 3600) out.push(`${sec}\u00a0s`);
  return out.join(" ") || "0\u00a0s";
}
/** The same for a screen reader: "2 hours 30 minutes". */
export function durWords(secs: number): string {
  const s = Math.max(0, Math.round(secs));
  const [d, h, m, sec] = parts(s);
  const named: [number, string][] = [[d, "day"], [h, "hour"], [m, "minute"], [s < 3600 ? sec : 0, "second"]];
  return named.filter(([n]) => n).map(([n, w]) => `${n} ${w}${n === 1 ? "" : "s"}`).join(" ") || "0 seconds";
}
const UNIT: Record<string, number> = { s: 1, sec: 1, secs: 1, m: 60, min: 60, mins: 60, h: 3600, hr: 3600, hours: 3600, hour: 3600, d: 86400, day: 86400, days: 86400, w: 604800, week: 604800, weeks: 604800 };
/** humantime text from the catalogue ("8h", "1h 30m") to seconds; 0 when it cannot be read. */
export function parseDur(text: string): number {
  let total = 0;
  for (const [, n, u] of String(text).matchAll(/(\d+)\s*([a-z]+)/g)) total += Number(n) * (UNIT[u!] || 0);
  return total;
}
export function leftText(secs: number): string {
  if (secs <= 0) return "0:00";
  if (secs >= 3600) return `${Math.floor(secs / 3600)}\u00a0h ${String(Math.floor((secs % 3600) / 60)).padStart(2, "0")}\u00a0min`;
  if (calm() && secs >= 60) return `${Math.ceil(secs / 60)}\u00a0min`;
  return `${Math.floor(secs / 60)}:${String(secs % 60).padStart(2, "0")}`;
}
export const clock = (t: number): string => new Date(t * 1000).toLocaleTimeString([], { hour: "numeric", minute: "2-digit" });
/** "" for today, else " tomorrow", " yesterday" or " Mon, 3 Feb" (with the space in front). */
export function day(t: number): string {
  const d = new Date(t * 1000), n = new Date(now() * 1000);
  const midnight = (x: Date) => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const days = Math.round((midnight(d) - midnight(n)) / 86400000);
  if (days === 0) return "";
  if (days === 1) return " tomorrow";
  if (days === -1) return " yesterday";
  return " " + d.toLocaleDateString([], { weekday: "short", day: "numeric", month: "short" });
}
export const at = (t: number): string => `${clock(t)}${day(t)}`;
export function agoText(t: number): string {
  const s = now() - t;
  if (s < 10) return "just now";
  if (s < 60) return `${Math.floor(s / 10) * 10}\u00a0s ago`;
  if (s < 3600) return `${Math.round(s / 60)}\u00a0min ago`;
  if (s < 86400) return `${Math.round(s / 3600)}\u00a0h ago`;
  return at(t).trim();
}
export const shortDur = (s: number): string => (s < 60 ? "less than 1 min" : dur(Math.round(s / 60) * 60));
