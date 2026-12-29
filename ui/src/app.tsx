// The frame: masthead with the state sign, navigation, and the one view that is open (with its list beside it on a wide
// screen). Every view is addressable by the URL hash, so Back works.
import type { ComponentChildren } from "preact";
import { boot, refresh } from "./actions";
import { AccessView } from "./access";
import { Chooser } from "./chooser";
import { DOWN, Dock } from "./dock";
import { History, Home, Moves } from "./home";
import { Icon } from "./icons";
import type { IconName } from "./icons";
import { Legend, Settings } from "./settings";
import { SignIn } from "./signin";
import { S, shown, sideView } from "./state";
import type { View } from "./state";

/**
 * The state sign in the masthead explains itself: a dot and a word. Up to date (the lists are current and update by
 * themselves), Updating, Updated, or what is wrong (Offline, No server, No storage; No new access while the lists are
 * current but creating access fails). It is also the update control.
 */
function Sync() {
  const state = S.sync, down = DOWN[(S.stale && S.stale.down) || "other"];
  const upToDate = S.minting ? "No new access" : "Up to date";
  return (
    <button type="button" class={"sync" + (state === "done" ? " is-fresh" : "")} id="sync" data-state={state === "done" ? "live" : state} hidden={S.phase !== "app"} aria-busy={state === "busy" ? "true" : undefined}
      aria-label={state === "busy" ? "Updating the lists" : state === "stale" ? `${down[1]} The lists are old. Update now` : S.minting ? "The lists are up to date, but new access cannot be created at the moment. Update now" : "Up to date: everything here updates by itself. Update now"}
      onClick={() => refresh({ manual: true })}>
      <span class="sync-dot" aria-hidden="true" /><span id="sync-text">{state === "busy" ? "Updating" : state === "done" ? "Updated" : state === "stale" ? down[0] : upToDate}</span>
    </button>
  );
}
const TABS: [View, string, IconName][] = [["now", "Home", "live"], ["history", "History", "clock"], ["settings", "Settings", "settings"]];
function Nav({ at }: { at: View }) {
  const n = S.lists.need.length;
  return (
    <nav id="nav" class="nav" aria-label="Sections" data-at={TABS.findIndex(([v]) => v === at)} hidden={S.phase !== "app"}>
      <span class="nav-ind" aria-hidden="true" />
      {TABS.map(([v, title, sign]) => (
        <a href={"#" + v} id={"nav-" + v} aria-current={v === at ? "page" : undefined} aria-label={v !== "now" ? undefined : n ? `Home, ${n} ${n === 1 ? "request needs" : "requests need"} you` : "Home"}>
          <Icon name={sign} /><span class="nav-t">{title}</span>
          {/* the number of what needs me; it blips when it changes */}
          {v === "now" && <span class={"nav-n" + (S.bumped ? " is-bump" : "")} id="nav-n" key={n} hidden={!n}>{n || ""}</span>}
        </a>
      ))}
      <Dock at="nav" />
    </nav>
  );
}
export function App() {
  const app = S.phase === "app", view = app ? S.view : "", side = app ? sideView() : null;
  // a view is on screen when it is the open one, or the list beside an open access
  const section = (v: View, labelled: string, content: () => ComponentChildren) => {
    const on = v === view || v === side;
    return <section id={"view-" + v} class={"view" + (v === side ? " is-side" : v === view && S.motion ? " is-in" + (S.motion.back ? " is-back" : "") : "")} aria-labelledby={labelled} hidden={!on}>{on && content()}</section>;
  };
  return (
    <>
      <a class="skip" href="#main">Skip to content</a>
      <div class="frame">
        <div class="shell" id="shell" data-view={view || (S.phase === "signin" ? "signin" : "boot")}>
          <header class="mast">
            <p class="wordmark"><span class="wordmark-tick" aria-hidden="true" /><span class="wordmark-name">vibegrant</span></p>
            <Sync />
          </header>
          <Nav at={side || (view === "history" || view === "settings" ? view : "now")} />
          <main id="main" tabIndex={-1} data-split={side ? "true" : undefined} data-stale={S.stale ? "true" : undefined}>
            {(S.phase === "boot" || S.phase === "fail") && (
              <section id="boot" class="boot" aria-live="polite">
                <p id="boot-text" class="boot-text" hidden={!S.bootSlow}>Opening vibegrant</p>
                {S.bootFail && (
                  <div id="boot-fail">
                    <h1>vibegrant does not answer</h1>
                    <p id="boot-fail-text">{S.bootFail.text}</p>
                    <button type="button" class="btn primary" id="boot-retry" onClick={boot}>Try again</button>
                    <details class="raw"><summary>Technical detail</summary><code id="boot-fail-raw">{S.bootFail.raw}</code></details>
                  </div>
                )}
              </section>
            )}
            {S.phase === "signin" && <SignIn />}
            <Moves>
              {section("now", "h-now", () => <Home side={side === "now"} />)}
              {section("request", "h-request", () => <AccessView x={shown()} />)}
              {section("give", "h-give", () => <Chooser />)}
              {section("history", "h-history", () => <History />)}
              {section("settings", "h-settings", () => <Settings />)}
            </Moves>
          </main>
        </div>
      </div>
      <Legend />
      <p id="say" class="vh" role="status">{S.say}</p>
      <Dock at="free" />
    </>
  );
}
