// Builds the files that the server embeds: ui/src and ui/static -> ../app (index.html, app.js, app.css, sw.js,
// manifest.webmanifest, icons). The output is not minified, so that the shipped file can be read and reviewed.
//   node build.mjs            write ../app
//   node build.mjs --check    build into a temporary directory and fail if ../app differs (for CI)
import { build } from "esbuild";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const app = path.join(here, "..", "app");
const check = process.argv.includes("--check");
const out = check ? fs.mkdtempSync(path.join(os.tmpdir(), "vibegrant-ui-")) : app;
const STATIC = ["index.html", "app.css", "manifest.webmanifest", "icon.svg", "icon-192.png", "icon-512.png"];
const fail = (text) => { console.error("build: " + text); process.exit(1); };

const common = { bundle: true, format: "iife", target: "es2020", minify: false, sourcemap: false, charset: "utf8", legalComments: "inline", logLevel: "warning" };
await build({ ...common, entryPoints: [path.join(here, "src/main.tsx")], outfile: path.join(out, "app.js"), jsx: "automatic", jsxImportSource: "preact" });
// the service worker is a file of its own, not part of the bundle
await build({ ...common, entryPoints: [path.join(here, "src/sw.ts")], outfile: path.join(out, "sw.js") });
for (const f of STATIC) fs.copyFileSync(path.join(here, "static", f), path.join(out, f));
const built = ["app.js", "sw.js", ...STATIC];

// The app is served under any path: nothing may name the path it is served at. Every address comes from src/root.ts
// (the page) or from the scope (the service worker); the page and the manifest use relative addresses.
const text = (dir, f) => fs.readFileSync(path.join(dir, f), "utf8");
for (const f of built.filter((f) => !f.endsWith(".png"))) {
  const lines = text(out, f).split("\n").map((l, i) => [i + 1, l]).filter(([, l]) => /["'`(=]\/app\b/.test(l));
  if (lines.length) fail(`${f} names an absolute path:\n` + lines.map(([n, l]) => `  ${n}: ${l.trim().slice(0, 160)}`).join("\n"));
}
// Text from agents and from the server only ever becomes a text node: the app's own code never writes markup.
const sources = fs.readdirSync(path.join(here, "src")).map((f) => [f, text(path.join(here, "src"), f)]);
for (const [f, src] of sources) {
  if (/dangerouslySetInnerHTML|innerHTML|outerHTML|insertAdjacentHTML|document\.write|\beval\(|new Function/.test(src)) fail(`src/${f} writes markup or evaluates text`);
}

if (check) {
  const differ = built.filter((f) => !fs.existsSync(path.join(app, f)) || !fs.readFileSync(path.join(app, f)).equals(fs.readFileSync(path.join(out, f))));
  const extra = fs.readdirSync(app).filter((f) => !built.includes(f));
  fs.rmSync(out, { recursive: true, force: true });
  if (differ.length || extra.length) fail(`app/ is not what ui/ builds. Run "npm run build" in ui/ and commit app/.${differ.length ? " Differs: " + differ.join(", ") + "." : ""}${extra.length ? " Not built from ui/: " + extra.join(", ") + "." : ""}`);
  console.log("app/ is up to date with ui/");
} else {
  for (const f of built) console.log(`${String(fs.statSync(path.join(out, f)).size).padStart(7)}  app/${f}`);
}
