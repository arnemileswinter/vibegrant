// vibegrant service worker: shows the push, tells open windows to update, opens the request on tap.
// It caches nothing: the app always shows the server's current state.
// It knows no path of its own: everything is under its scope, which is the directory of the app.
/// <reference lib="webworker" />
const sw = self as unknown as ServiceWorkerGlobalScope;
const scope = (): string => sw.registration.scope;
const windows = (): Promise<readonly WindowClient[]> => sw.clients.matchAll({ type: "window", includeUncontrolled: true });

sw.addEventListener("install", () => { sw.skipWaiting(); });
sw.addEventListener("activate", (e) => e.waitUntil(sw.clients.claim()));

sw.addEventListener("push", (e) => {
  let d: { title?: string; body?: string; request?: unknown } = {};
  try { d = e.data!.json(); } catch { d = { title: "vibegrant", body: e.data ? e.data.text() : "" }; }
  const request = typeof d.request === "string" ? d.request : "";
  const icon = new URL("icon-192.png", scope()).href;
  e.waitUntil(Promise.all([
    sw.registration.showNotification(d.title || "vibegrant", { body: d.body || "", tag: request || "vibegrant", data: { request }, requireInteraction: true, icon, badge: icon }),
    windows().then((ws) => { for (const w of ws) w.postMessage({ type: "push", request }); }),
  ]));
});

sw.addEventListener("notificationclick", (e) => {
  e.notification.close();
  const request: string = (e.notification.data && e.notification.data.request) || "";
  e.waitUntil(windows().then((ws) => {
    for (const w of ws) {
      if (w.url.startsWith(scope())) {
        // An open window keeps its state (typed choices, scroll): it is told which request to show.
        if (request) w.postMessage({ type: "open", request });
        return w.focus();
      }
    }
    return sw.clients.openWindow(scope() + (request ? "#r=" + request : ""));
  }));
});
