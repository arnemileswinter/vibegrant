// vibegrant approver app. Agent-controlled and server text only ever becomes a text node (JSX), never markup.
import { render } from "preact";
import { boot, wire } from "./actions";
import { App } from "./app";
import { measure } from "./dock";
import { emit, onChange } from "./state";

const root = document.getElementById("root") as HTMLElement;
onChange(() => { render(<App />, root); measure(); });
window.addEventListener("resize", emit); // where the messages sit depends on the width (the navigation moves to the top)
wire();
boot();
