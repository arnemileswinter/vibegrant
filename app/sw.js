"use strict";
(() => {
  // src/sw.ts
  var sw = self;
  var scope = () => sw.registration.scope;
  var windows = () => sw.clients.matchAll({ type: "window", includeUncontrolled: true });
  sw.addEventListener("install", () => {
    sw.skipWaiting();
  });
  sw.addEventListener("activate", (e) => e.waitUntil(sw.clients.claim()));
  sw.addEventListener("push", (e) => {
    let d = {};
    try {
      d = e.data.json();
    } catch {
      d = { title: "vibegrant", body: e.data ? e.data.text() : "" };
    }
    const request = typeof d.request === "string" ? d.request : "";
    const icon = new URL("icon-192.png", scope()).href;
    e.waitUntil(Promise.all([
      sw.registration.showNotification(d.title || "vibegrant", { body: d.body || "", tag: request || "vibegrant", data: { request }, requireInteraction: true, icon, badge: icon }),
      windows().then((ws) => {
        for (const w of ws) w.postMessage({ type: "push", request });
      })
    ]));
  });
  sw.addEventListener("notificationclick", (e) => {
    e.notification.close();
    const request = e.notification.data && e.notification.data.request || "";
    e.waitUntil(windows().then((ws) => {
      for (const w of ws) {
        if (w.url.startsWith(scope())) {
          if (request) w.postMessage({ type: "open", request });
          return w.focus();
        }
      }
      return sw.clients.openWindow(scope() + (request ? "#r=" + request : ""));
    }));
  });
})();
