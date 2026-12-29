// The server: one typed call per endpoint, and the one place where a failure gets its code and its words.
import { at } from "./root";
import { heard } from "./time";
import type { Ceremony, Grant, Health, Link, LinkSetup, Me, PushDevice, Req, Status } from "./model";
import type { CreateOptions, Credential, GetOptions } from "./webauthn";

/** A call that failed: no answer (`network`), or the server's `{"error","code"}` with its status. */
export class ApiError extends Error {
  status = 0; code = ""; ref = ""; retryAfter = 0; network = false; timeout = false;
  constructor(message: string, more: Partial<ApiError> = {}) { super(message); Object.assign(this, more); }
}
/** A failure that already has its words for the person. */
export class Plain extends Error { constructor(public plain: string) { super(plain); } }
/** What the server prepared is not what the screen showed. */
export class Changed extends Error {}

/** What the app does when any call says the sign-in is over, or the storage is down. Set by the state module. */
export const on = { signedOut: (): void => {}, unavailable: (): void => {} };

async function call<T>(path: string, body?: unknown, method?: string): Promise<T> {
  let r: Response;
  // No request may hang without an end: reading gives up after 10 s, changing after 45 s.
  const ac = new AbortController();
  const timer = setTimeout(() => ac.abort(), body === undefined ? 10000 : 45000);
  try {
    r = await fetch(at("api/" + path), {
      method: method || (body === undefined ? "GET" : "POST"),
      headers: body === undefined ? {} : { "content-type": "application/json" },
      body: body === undefined ? undefined : JSON.stringify(body),
      credentials: "same-origin", cache: "no-store", signal: ac.signal,
    });
  } catch (e) {
    const timeout = ac.signal.aborted;
    throw new ApiError(timeout ? "no answer in time" : String((e as Error | null)?.message || e), { network: true, timeout });
  } finally {
    clearTimeout(timer);
  }
  heard(r.headers.get("date"));
  if (r.status === 204) return null as T;
  // The typed boundary: the body is the server's JSON. An error has the shape below; the callers name the type of the rest.
  const j: unknown = await r.json().catch(() => ({}));
  if (!r.ok) {
    const err = (j || {}) as { error?: string; code?: string; ref?: string };
    if (r.status === 401) on.signedOut();
    else if (r.status === 503) on.unavailable();
    throw new ApiError(err.error || r.statusText || `HTTP ${r.status}`, { status: r.status, code: err.code || "", ref: err.ref || "", retryAfter: Number(r.headers.get("retry-after")) || 0 });
  }
  return j as T;
}

type Started<O> = Ceremony<O>;
export const server = {
  me: () => call<Me>("me"),
  requests: () => call<Req[]>("requests"),
  links: () => call<Link[]>("links"),
  health: () => call<Health>("health"),
  loginStart: (person: string) => call<Started<GetOptions>>("login/start", { person }),
  loginFinish: (ceremony: string, credential: Credential) => call<{ person: string }>("login/finish", { ceremony, credential }),
  enrolStart: (person: string, code: string) => call<Started<CreateOptions>>("enrol/start", { person, code }),
  enrolFinish: (ceremony: string, credential: Credential) => call<{ person: string }>("enrol/finish", { ceremony, credential }),
  logout: () => call<null>("logout", {}),
  /** `ttl`: a shorter time than asked, as humantime text; null approves what was asked. */
  approveStart: (id: string, ttl: string | null) => call<Started<GetOptions> & { summary: { grant?: Grant } }>(`requests/${id}/approve`, { ttl }),
  linkStart: (setup: LinkSetup) => call<Started<GetOptions>>("links", setup),
  /** Finishes an approval (answers `status`) or a link (answers `url`). */
  actFinish: (ceremony: string, credential: Credential) => call<{ status?: Status; url?: string }>("act/finish", { ceremony, credential }),
  deny: (id: string) => call<null>(`requests/${id}/deny`, {}),
  /** 204, or 202 with `code: "revocation_pending"`: the agent is cut off, the record follows. */
  revoke: (id: string) => call<null | { code?: string }>(`requests/${id}/revoke`, {}),
  linkRevoke: (id: string) => call<null>(`links/${id}/revoke`, {}),
  pushList: () => call<PushDevice[]>("push"),
  pushAdd: (sub: { endpoint: string; p256dh: string; auth: string }) => call<null>("push", sub),
  pushRemove: (which: { endpoint: string } | { id: string }) => call<null>("push", which, "DELETE"),
};

/** Which part is missing when the lists cannot be updated. */
export type Down = "offline" | "server" | "storage";
interface Told { text: string; gone?: boolean; down?: Down }
/** A failure in plain words with the next step; the raw text and the server's reference stay available. */
export interface Explained extends Told { code: string; raw: string; ref: string }

/**
 * The one place where a failure gets its code. The server sends a stable `code` with every error; that code wins.
 * What happens in the browser (no network, the passkey sheet) gets a code of its own here, and nowhere else.
 */
export function codeOf(e: unknown): string {
  if (!e) return "unknown";
  if (e instanceof Changed) return "conflict";
  if (e instanceof Plain) return "plain";
  if ((e as Error).name === "AbortError") return "passkey_cancelled";
  if (typeof DOMException !== "undefined" && e instanceof DOMException) {
    return ({ NotAllowedError: "passkey_not_done", InvalidStateError: "passkey_exists", SecurityError: "passkey_origin", NotSupportedError: "passkey_unsupported" } as Record<string, string>)[e.name] || "passkey_error";
  }
  if (!(e instanceof ApiError)) return "unknown";
  if (e.network && navigator.onLine === false) return "offline";
  if (e.network || e.status === 502 || e.status === 504) return "unreachable";
  if (e.code in ERRORS) return e.code;
  if (e.status === 401) return "not_signed_in";
  if (e.status === 503) return "storage_unavailable";
  return "unknown";
}
/** Plain words for each code. `u` says what did not happen ("Nothing was approved."). `gone`: the lists are out of date; `down`: which part is missing. */
const ERRORS: Record<string, (u: string, e: unknown) => Told> = {
  // from the browser
  plain: (_u, e) => ({ text: (e as Plain).plain }),
  passkey_cancelled: (u) => ({ text: `The passkey check was cancelled. ${u}` }),
  passkey_not_done: (u) => ({ text: `The passkey check did not finish: it was cancelled, it timed out, or your fingerprint, face or PIN was not accepted. ${u} You can try again.` }),
  passkey_exists: () => ({ text: "This device already has a passkey for this name. Go back and sign in with it." }),
  passkey_origin: (u) => ({ text: `Passkeys do not work at this web address. Open vibegrant at its usual address. ${u}` }),
  passkey_unsupported: (u) => ({ text: `This browser cannot use passkeys. Use a current browser on a device with a screen lock. ${u}` }),
  passkey_error: (u) => ({ text: `The passkey check failed. ${u} You can try again.` }),
  offline: (u) => ({ text: `This device is offline. ${u} Go online, then try again.`, down: "offline" }),
  unreachable: (u) => ({ text: `The vibegrant server does not answer. ${u} Try again in a minute. If it keeps failing, tell your administrator.`, down: "server" }),
  // from the server: its stable codes
  not_signed_in: (u) => ({ text: `Your sign-in has ended. ${u} Sign in again.` }),
  forbidden: (u) => ({ text: `You are not allowed to do this. ${u} Your administrator decides who may approve what.` }),
  bad_origin: (u) => ({ text: `vibegrant refused this because it did not come from its own page. ${u} Reload the page and try again.` }),
  passkey_failed: (u) => ({ text: `vibegrant did not accept the passkey check: your fingerprint, face or PIN was not confirmed, or this passkey is not known. ${u} Try again. If it keeps failing, ask your administrator to check your passkey.` }),
  invalid_input: (u, e) => ({ text: `vibegrant did not accept these values${msg(e) ? ` (${msg(e)})` : ""}. ${u} Change them and try again.` }),
  ceremony_expired: (u) => ({ text: `The confirmation took longer than 5 minutes and has expired. ${u} Press the button again.` }),
  not_found: (u) => ({ text: `This is no longer open: another person decided it, or its time ran out. ${u}`, gone: true }),
  conflict: (u) => ({ text: `This changed while you were confirming. ${u} Look at it again and decide.`, gone: true }),
  rate_limited: (u, e) => ({ text: `Too many tries. ${u} Wait ${e instanceof ApiError && e.retryAfter ? `${e.retryAfter} seconds` : "a minute"}, then try again.` }),
  storage_unavailable: (u) => ({ text: `vibegrant cannot reach its storage (OpenBao), which keeps the requests and hands out access. ${u} Try again in a minute. If it keeps failing, tell your administrator.`, down: "storage" }),
  mint_failed: (u) => ({ text: `vibegrant reached OpenBao, but OpenBao did not create the access in the cluster. ${u} Trying again is unlikely to help. Give your administrator the reference below.` }),
  mint_unanswered: (u) => ({ text: `vibegrant reached OpenBao, but OpenBao did not say in time whether it created the access in the cluster. ${u} If it was created after all, nobody received it, and it ends by itself. You can try again. If it keeps failing, give your administrator the reference below.` }),
  unknown: (u, e) => ({ text: `vibegrant refused this${e instanceof ApiError && e.status ? ` (code ${e.status})` : ""}. ${u} Try again. If it keeps failing, show the technical detail to your administrator.` }),
};
const msg = (e: unknown): string => String((e as Error | null)?.message || "");
export function explain(e: unknown, undone = "Nothing was changed."): Explained {
  const code = codeOf(e);
  const x = ERRORS[code]!(undone, e);
  const raw = code === "plain" || code === "passkey_cancelled" ? "" : msg(e);
  return { code, raw, ref: e instanceof ApiError ? e.ref : "", ...x, text: x.text.replace(/\s+/g, " ").trim() };
}
