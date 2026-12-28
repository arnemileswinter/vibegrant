self.addEventListener("push", (e) => {
  let d = {};
  try { d = e.data.json(); } catch (_) { d = { title: "vibegrant", body: e.data ? e.data.text() : "" }; }
  e.waitUntil(self.registration.showNotification(d.title || "vibegrant", {
    body: d.body || "", tag: d.request || "vibegrant", data: { request: d.request }, requireInteraction: true,
  }));
});

self.addEventListener("notificationclick", (e) => {
  e.notification.close();
  const url = "/app/" + (e.notification.data && e.notification.data.request ? "#r=" + e.notification.data.request : "");
  e.waitUntil(self.clients.matchAll({ type: "window" }).then((ws) => {
    for (const w of ws) { if (w.url.includes("/app/")) { w.navigate(url); return w.focus(); } }
    return self.clients.openWindow(url);
  }));
});
