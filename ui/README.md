# vibegrant approver app: sources

The app that people approve with: TypeScript and [Preact](https://preactjs.com), built into `../app/`, which is the
directory the Rust server embeds (`include_str!` in `src/app.rs`).

    npm ci
    npm run build        # tsc --noEmit (strict), then esbuild -> ../app/
    npm run check-built  # builds into a temporary directory and fails if ../app/ differs

**The built files in `app/` are committed.** `cargo build`, `flake.nix` and CI need no Node. After any change here run
`npm run build` and commit `app/` together with the change; `npm run check-built` is the check for CI.

The output is one readable file, `app/app.js` (not minified, no source map), plus `sw.js`, `index.html`, `app.css`,
the manifest and the icons, which are copied from `static/`.

## Dependencies

Runtime: `preact`, nothing else (no router, no state library, no CSS framework, no icon package).
Development: `typescript` (type check only) and `esbuild` (bundle). Versions are exact; `package-lock.json` is committed.

## Layout

| File | What it holds |
|---|---|
| `src/root.ts` | Where the app is served. The only module that knows a path (see below) |
| `src/api.ts` | One typed call per endpoint of `/app/api`; the one table from the server's error `code` to words |
| `src/webauthn.ts` | Passkey calls (base64url to bytes and back) |
| `src/model.ts`, `src/time.ts` | Types of what the server sends; pure functions over them (stage, risk, times) |
| `src/state.ts` | The store `S`, per-request and per-link interface state, selectors, messages, `emit()` |
| `src/actions.ts` | Everything the app does: loading and polling, routing, approve, deny, stop, links, notifications, sign-in state |
| `src/say.ts` | The pictures in words: the sentences behind every diagram, the accessible names of rows |
| `src/icons.tsx`, `src/parts.tsx` | The signs; the access diagram, risk meter, marks, stamps, notes, two-step buttons |
| `src/rows.tsx`, `src/dock.tsx` | Rows of the lists; messages and the pinned action bar |
| `src/home.tsx`, `src/access.tsx`, `src/chooser.tsx`, `src/settings.tsx`, `src/signin.tsx` | The views (Home and History; one access through its stages; set-up of a link; Settings and the legend; sign-in and enrolment) |
| `src/app.tsx`, `src/main.tsx` | The frame (masthead, navigation, the open view) and the start |
| `src/sw.ts` | The service worker: a small file of its own, not part of the bundle |
| `static/` | `index.html`, `app.css` (plain stylesheet with the design tokens), manifest, icons |

How it draws: one store, and every change ends with `emit()`, which renders the whole tree again at once
(`render(<App />, root)`). Preact keeps the DOM nodes, so focus, typed input and scroll position survive; because the
tree is drawn before `emit()` returns, an action can move the focus right after it.

## Rules that the build checks

- **No path of its own.** The server writes the public root into the page
  (`<meta name="vibegrant-root" content="/vibegrant/">`, from the path of `VG_PUBLIC_URL`); `src/root.ts` reads that
  one tag and every address is built from it. Without the tag (a development proxy that serves the raw file) the
  directory of the document is used. `index.html` and the manifest use relative addresses (the server writes the
  page's own addresses out in full), and the service worker works from its scope. The build fails if any built file
  names an absolute `/app` path.
- **No markup from text.** Text from agents and from the server only ever goes through JSX text nodes. The build
  fails if a source uses `dangerouslySetInnerHTML`, `innerHTML` and the like, or `eval`. The Content-Security-Policy
  that the server sends (no inline script, no inline style, no eval) stays as it is.
- **No inline styles in markup.** Styles are in `app.css`; the few values that depend on time are set through the DOM.

## Testing

The end-to-end test drives the real server with virtual passkeys in Chrome (outside this repository:
`harness/tests/buttons.mjs`). It selects by the ids, roles and `data-act` / `data-k` attributes in these sources, so
keep them when moving markup around.
