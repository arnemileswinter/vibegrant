// Where the app is served. The server writes one tag into the page, <meta name="vibegrant-root" content="/vibegrant/">
// (the path of VG_PUBLIC_URL), and every address the app uses is built from it here: the API, the service worker and its
// scope, the icons. No other module holds a path.

function appDir(): string {
  const meta = document.querySelector('meta[name="vibegrant-root"]');
  const root = meta ? meta.getAttribute("content") || "" : "";
  if (root.startsWith("/")) return (root.endsWith("/") ? root : root + "/") + "app/";
  // No tag (a development proxy serves the raw file): the directory of this document.
  const path = new URL(document.baseURI).pathname;
  const last = path.slice(path.lastIndexOf("/") + 1);
  return last && !last.includes(".") ? path + "/" : path.slice(0, path.lastIndexOf("/") + 1);
}

/** The directory of the app, with a slash at both ends: "<root>app/". It is also the scope of the service worker. */
export const APP = appDir();
/** The address of something the server serves under the app: `at("api/me")`, `at("sw.js")`. */
export const at = (rel: string): string => APP + rel;
