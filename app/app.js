"use strict";

const $ = (id) => document.getElementById(id);
const b64u = {
  toBuf: (s) => Uint8Array.from(atob(s.replace(/-/g, "+").replace(/_/g, "/").padEnd(Math.ceil(s.length / 4) * 4, "=")), (c) => c.charCodeAt(0)).buffer,
  from: (b) => btoa(String.fromCharCode(...new Uint8Array(b))).replace(/\+/g, "-").replace(/\//g, "_").replace(/=+$/, ""),
};
const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const say = (t) => { $("msg").textContent = t || ""; };
const dur = (s) => s >= 3600 ? `${Math.round(s / 360) / 10} h` : `${Math.round(s / 60)} min`;
const when = (t) => new Date(t * 1000).toLocaleString();

async function api(path, body, method) {
  const r = await fetch("/app/api/" + path, {
    method: method || (body === undefined ? "GET" : "POST"),
    headers: body === undefined ? {} : { "content-type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
    credentials: "same-origin",
  });
  if (r.status === 204) return null;
  const j = await r.json().catch(() => ({}));
  if (!r.ok) { const e = new Error(j.error || r.statusText); e.status = r.status; throw e; }
  return j;
}

async function create(options) {
  const pk = options.publicKey;
  pk.challenge = b64u.toBuf(pk.challenge);
  pk.user.id = b64u.toBuf(pk.user.id);
  (pk.excludeCredentials || []).forEach((c) => { c.id = b64u.toBuf(c.id); });
  const c = await navigator.credentials.create({ publicKey: pk });
  return {
    id: c.id, rawId: b64u.from(c.rawId), type: c.type, extensions: c.getClientExtensionResults(),
    response: { attestationObject: b64u.from(c.response.attestationObject), clientDataJSON: b64u.from(c.response.clientDataJSON) },
  };
}

async function assert(options) {
  const pk = options.publicKey;
  pk.challenge = b64u.toBuf(pk.challenge);
  (pk.allowCredentials || []).forEach((c) => { c.id = b64u.toBuf(c.id); });
  const c = await navigator.credentials.get({ publicKey: pk });
  return {
    id: c.id, rawId: b64u.from(c.rawId), type: c.type, extensions: c.getClientExtensionResults(),
    response: {
      authenticatorData: b64u.from(c.response.authenticatorData), clientDataJSON: b64u.from(c.response.clientDataJSON),
      signature: b64u.from(c.response.signature), userHandle: c.response.userHandle ? b64u.from(c.response.userHandle) : null,
    },
  };
}

/// A passkey step-up: the server prepared exactly what will happen; the assertion confirms it.
async function act(start) {
  const credential = await assert(start.options);
  return api("act/finish", { ceremony: start.ceremony, credential });
}

let me = null;

async function boot() {
  try { me = await api("me"); } catch (e) { me = null; }
  $("signin").hidden = !!me;
  $("home").hidden = !me;
  $("name").value = localStorage.getItem("vibegrant-name") || "";
  if (me) { renderEnts(); await refresh(); }
}

$("login").onclick = async () => {
  try {
    const name = $("name").value.trim();
    localStorage.setItem("vibegrant-name", name);
    const s = await api("login/start", { person: name });
    await api("login/finish", { ceremony: s.ceremony, credential: await assert(s.options) });
    say(""); boot();
  } catch (e) { say(e.message); }
};

$("enrol").onclick = async () => {
  try {
    const name = $("name").value.trim();
    localStorage.setItem("vibegrant-name", name);
    const s = await api("enrol/start", { person: name, code: $("code").value.trim() });
    await api("enrol/finish", { ceremony: s.ceremony, credential: await create(s.options) });
    say("Passkey enrolled."); boot();
  } catch (e) { say(e.message); }
};

$("logout").onclick = async () => { await api("logout", {}); boot(); };

$("tab-req").onclick = () => { $("requests").hidden = false; $("links").hidden = true; $("tab-req").classList.add("on"); $("tab-links").classList.remove("on"); };
$("tab-links").onclick = () => { $("requests").hidden = true; $("links").hidden = false; $("tab-links").classList.add("on"); $("tab-req").classList.remove("on"); refreshLinks(); };

$("push").onclick = async () => {
  try {
    if (!("serviceWorker" in navigator) || !("PushManager" in window)) throw new Error("This browser has no Web Push; add the app to the home screen first.");
    const reg = await navigator.serviceWorker.register("/app/sw.js", { scope: "/app/" });
    if ((await Notification.requestPermission()) !== "granted") throw new Error("Notifications are not allowed.");
    const sub = (await reg.pushManager.getSubscription()) ||
      (await reg.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: b64u.toBuf(me.vapid) }));
    const j = sub.toJSON();
    await api("push", { endpoint: j.endpoint, p256dh: j.keys.p256dh, auth: j.keys.auth });
    say("Notifications on for this device.");
  } catch (e) { say(e.message); }
};

function marks(list) { return (list || []).map((m) => `<span class="mark ${esc(m)}">${esc(m)}</span>`).join(""); }

function requestCard(r, focus) {
  const scope = r.cluster_wide ? "cluster-wide" : `namespace <b>${esc(r.namespace)}</b>`;
  let actions = "";
  if (r.status === "pending" && !r.approved_by_me) {
    actions = `<div class="row"><button class="ok" data-a="approve" data-id="${esc(r.id)}">Approve ${dur(r.ttl_seconds)}</button>
      <input data-ttl="${esc(r.id)}" placeholder="shorter, e.g. 30m" style="width:9em"><button data-a="narrow" data-id="${esc(r.id)}">Approve shorter</button>
      <button class="bad" data-a="deny" data-id="${esc(r.id)}">Deny</button></div>`;
  } else if (r.status === "approved") {
    actions = `<div class="row"><button class="bad" data-a="revoke" data-id="${esc(r.id)}">Revoke</button>
      <span class="dim">until ${when(r.expires)}${r.delivered ? ", delivered" : ", not fetched yet"}</span></div>`;
  }
  const q = r.quorum > 1 ? ` · approvals ${r.approvals.length}/${r.quorum}` : "";
  return `<div class="card${focus ? " focus" : ""}" id="r-${esc(r.id)}">
    <div>${marks(r.marks)}<b>${esc(r.entitlement)}</b> · ${scope} · ${dur(r.ttl_seconds)} · <span class="dim">${esc(r.status)}${q}</span></div>
    <div class="dim">${esc(r.description)}</div>
    <div>Allows: ${esc(r.permissions)}</div>
    <div class="quote">“${esc(r.reason)}” (the agent's words)</div>
    <div class="dim mono">key ${esc(r.key_fingerprint.slice(0, 16))}… · asked ${when(r.created)}</div>
    ${actions}</div>`;
}

async function refresh() {
  const focus = (location.hash.match(/r=([\w-]+)/) || [])[1];
  const rs = await api("requests");
  const pending = rs.filter((r) => r.status === "pending");
  const live = rs.filter((r) => r.status === "approved");
  const past = rs.filter((r) => r.status !== "pending" && r.status !== "approved").slice(0, 10);
  $("requests").innerHTML =
    `<h2>Waiting</h2>${pending.map((r) => requestCard(r, r.id === focus)).join("") || '<div class="dim">Nothing waiting.</div>'}` +
    `<h2>Active</h2>${live.map((r) => requestCard(r, r.id === focus)).join("") || '<div class="dim">No active grants.</div>'}` +
    `<h2>Recent</h2>${past.map((r) => requestCard(r)).join("") || '<div class="dim">Nothing yet.</div>'}`;
  if (focus) { const el = $("r-" + focus); if (el) el.scrollIntoView({ block: "center" }); }
}

$("requests").onclick = async (ev) => {
  const b = ev.target.closest("button[data-a]");
  if (!b) return;
  const id = b.dataset.id;
  try {
    if (b.dataset.a === "approve" || b.dataset.a === "narrow") {
      const ttl = b.dataset.a === "narrow" ? document.querySelector(`[data-ttl="${id}"]`).value.trim() : "";
      if (b.dataset.a === "narrow" && !ttl) throw new Error("Enter a shorter duration first.");
      const s = await api(`requests/${id}/approve`, { ttl: ttl || null });
      const r = await act(s);
      say(r.status === "approved" ? "Approved; the agent can fetch its access now." : "Approval recorded; more approvals needed.");
    } else if (b.dataset.a === "deny") {
      await api(`requests/${id}/deny`, {}); say("Denied.");
    } else if (b.dataset.a === "revoke") {
      if (!confirm("Revoke this grant now?")) return;
      await api(`requests/${id}/revoke`, {}); say("Revoked.");
    }
  } catch (e) { say(e.message); }
  refresh();
};

function renderEnts() {
  $("ents").innerHTML = me.entitlements.map((e, i) => `<label class="row"><input type="checkbox" value="${esc(e.name)}" ${i === 0 ? "checked" : ""}>
    <span>${marks(e.marks)}<b>${esc(e.name)}</b> <span class="dim">${esc(e.description)}, at most ${esc(e.max_ttl)}</span></span></label>`).join("")
    || '<div class="dim">You may grant nothing.</div>';
}

$("mklink").onclick = async () => {
  try {
    const entitlements = [...document.querySelectorAll("#ents input:checked")].map((i) => i.value);
    const s = await api("links", { entitlements, max_requests: Number($("nreq").value), valid: $("valid").value });
    const r = await act(s);
    $("newlink").innerHTML = `<div class="row mono">${esc(r.url)}</div><div class="row"><button id="copy">Copy</button>
      <span class="dim">Shown once. Paste it to your agent: “get yourself access via this link”.</span></div>`;
    $("copy").onclick = () => navigator.clipboard.writeText(r.url).then(() => say("Copied."));
    refreshLinks();
  } catch (e) { say(e.message); }
};

async function refreshLinks() {
  const ls = await api("links");
  $("linklist").innerHTML = ls.map((l) => `<div class="card"><b>${esc(l.entitlements.join(", "))}</b>
    <span class="dim">by ${esc(l.created_by)}, ${l.used}/${l.max_requests} used, ${l.usable ? "valid until " + when(l.expires) : "closed"}</span>
    ${l.usable ? `<div class="row"><button class="bad" data-link="${esc(l.id)}">Close</button></div>` : ""}</div>`).join("") || '<div class="dim">No links.</div>';
}

$("linklist").onclick = async (ev) => {
  const b = ev.target.closest("button[data-link]");
  if (!b) return;
  try { await api(`links/${b.dataset.link}/revoke`, {}); } catch (e) { say(e.message); }
  refreshLinks();
};

window.addEventListener("hashchange", () => { if (me) refresh(); });
setInterval(() => { if (me && !document.hidden && !$("requests").hidden) refresh().catch(() => {}); }, 10000);
if ("serviceWorker" in navigator) navigator.serviceWorker.register("/app/sw.js", { scope: "/app/" }).catch(() => {});
boot();
