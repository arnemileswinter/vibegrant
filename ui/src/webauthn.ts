// Passkeys: the browser's WebAuthn calls, with the server's base64url fields turned into bytes and back.
import type { Ceremony } from "./model";

export const b64u = {
  toBuf: (s: string): ArrayBuffer => Uint8Array.from(atob(s.replace(/-/g, "+").replace(/_/g, "/").padEnd(Math.ceil(s.length / 4) * 4, "=")), (c) => c.charCodeAt(0)).buffer,
  from: (b: ArrayBuffer): string => btoa(String.fromCharCode(...new Uint8Array(b))).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, ""),
};

/** The server's options: as the browser wants them, but every binary field is base64url text. */
type Wire<T> = { [K in keyof T]: T[K] extends BufferSource ? string : T[K] extends BufferSource | undefined ? string | undefined : T[K] };
type WireDescriptor = Wire<PublicKeyCredentialDescriptor>;
export type CreateOptions = Omit<PublicKeyCredentialCreationOptions, "challenge" | "user" | "excludeCredentials"> & { challenge: string; user: Wire<PublicKeyCredentialUserEntity>; excludeCredentials?: WireDescriptor[] };
export type GetOptions = Omit<PublicKeyCredentialRequestOptions, "challenge" | "allowCredentials"> & { challenge: string; allowCredentials?: WireDescriptor[] };
/** What goes back to the server: the credential with its binary fields as base64url. */
export interface Credential { id: string; rawId: string; type: string; extensions: AuthenticationExtensionsClientOutputs; response: Record<string, string | null> }

let ceremony: AbortController | null = null; // one passkey prompt at a time; starting another cancels the first

export const inCeremony = (): boolean => !!ceremony;
export function cancelCeremony(): void { if (ceremony) ceremony.abort(); }
async function withPasskey<T>(fn: (signal: AbortSignal) => Promise<T>): Promise<T> {
  if (!window.PublicKeyCredential || !navigator.credentials) throw new DOMException("no WebAuthn", "NotSupportedError");
  cancelCeremony();
  const ac = new AbortController();
  ceremony = ac;
  try { return await fn(ac.signal); } finally { if (ceremony === ac) ceremony = null; }
}
const descriptors = (list: WireDescriptor[] | undefined): PublicKeyCredentialDescriptor[] => (list || []).map((c) => ({ ...c, id: b64u.toBuf(c.id) }));
const head = (c: PublicKeyCredential) => ({ id: c.id, rawId: b64u.from(c.rawId), type: c.type, extensions: c.getClientExtensionResults() });

export function createPasskey(start: Ceremony<CreateOptions>): Promise<Credential> {
  return withPasskey(async (signal) => {
    const pk = start.options.publicKey;
    const publicKey: PublicKeyCredentialCreationOptions = { ...pk, challenge: b64u.toBuf(pk.challenge), user: { ...pk.user, id: b64u.toBuf(pk.user.id) }, excludeCredentials: descriptors(pk.excludeCredentials) };
    const c = await navigator.credentials.create({ publicKey, signal }) as PublicKeyCredential;
    const r = c.response as AuthenticatorAttestationResponse;
    return { ...head(c), response: { attestationObject: b64u.from(r.attestationObject), clientDataJSON: b64u.from(r.clientDataJSON) } };
  });
}
export function assertPasskey(start: Ceremony<GetOptions>): Promise<Credential> {
  return withPasskey(async (signal) => {
    const pk = start.options.publicKey;
    const publicKey: PublicKeyCredentialRequestOptions = { ...pk, challenge: b64u.toBuf(pk.challenge), allowCredentials: descriptors(pk.allowCredentials) };
    const c = await navigator.credentials.get({ publicKey, signal }) as PublicKeyCredential;
    const r = c.response as AuthenticatorAssertionResponse;
    return {
      ...head(c),
      response: {
        authenticatorData: b64u.from(r.authenticatorData), clientDataJSON: b64u.from(r.clientDataJSON),
        signature: b64u.from(r.signature), userHandle: r.userHandle ? b64u.from(r.userHandle) : null,
      },
    };
  });
}
