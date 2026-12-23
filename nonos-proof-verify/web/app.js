// NONOS Operating System (AGPL-3.0-or-later)
// The page: the form becomes the command line arguments and its files, the
// worker runs them through the module, and the v1 JSON report it prints is
// what is shown. The page decides nothing about a proof itself.

import { request } from "./npv.mjs";
import { clear, missing, mode, show, wire } from "./fields.js";
import { hide, render } from "./view.js";

const form = document.getElementById("form");
const go = document.getElementById("go");
const status = document.getElementById("status");
const worker = new Worker("worker.js", { type: "module" });
let ready = false, busy = false, nextId = 1, last = null;
const pending = new Map();

function say(text, cls = "") {
  status.textContent = text;
  status.className = cls;
}

function update() {
  if (busy) return;
  if (!ready) return;
  const empty = missing(form);
  go.disabled = empty.length > 0;
  say(empty.length ? "Add " + empty.join(", ").replace(/, ([^,]*)$/, " and $1") + "." : "");
}

worker.onmessage = ({ data }) => {
  if ("ready" in data) {
    ready = data.ready;
    if (ready) update(); else say("The verifier did not load: " + data.error, "error");
    return;
  }
  pending.get(data.id)?.(data);
  pending.delete(data.id);
};
worker.onerror = (e) => say("The verifier stopped: " + (e.message || "worker error"), "error");

function run(files, args) {
  const id = nextId++;
  const buffers = [...files.values()].map((b) => b.buffer);
  return new Promise((resolve) => {
    pending.set(id, resolve);
    worker.postMessage({ id, files, args }, buffers);
  });
}

async function verify(e) {
  e.preventDefault();
  if (busy || go.disabled) return;
  busy = true;
  go.disabled = true;
  // A result on screen is only ever that of this run: the last one goes first.
  hide();
  last = null;
  say("Checking the path and the STARK proof…", "busy");
  try {
    const m = mode(form);
    const { files, args } = await request((id) => id === "mode" ? { value: m } : document.getElementById(id));
    // --json goes before any "--", past which every argument is a file.
    const reply = await run(files, [args[0], "--json", ...args.slice(1)]);
    if (reply.error) throw new Error(reply.error);
    const report = JSON.parse(reply.out.stdout);
    last = { stdout: reply.out.stdout, mode: m };
    render({ code: reply.out.code, report, args, stderr: reply.out.stderr.trim(), ms: reply.ms });
    say("");
  } catch (err) {
    say("Error: " + err.message, "error");
  } finally {
    busy = false;
    update();
  }
}

async function copy(button) {
  const text = document.getElementById(button.dataset.copy).textContent;
  const was = button.textContent;
  try {
    await navigator.clipboard.writeText(text);
    button.textContent = "Copied";
  } catch {
    getSelection().selectAllChildren(document.getElementById(button.dataset.copy));
    button.textContent = "Selected";
  }
  setTimeout(() => { button.textContent = was; }, 1500);
}

// The file saved is the report exactly as the module printed it, so it is
// byte for byte what `nonos-proof-verify --json` prints for the same files.
function download() {
  if (!last) return;
  const url = URL.createObjectURL(new Blob([last.stdout], { type: "application/json" }));
  const a = Object.assign(document.createElement("a"), { href: url, download: `nonos-proof-verify-${last.mode}.json` });
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 0);
}

function again() {
  const m = mode(form);
  clear(form);
  form.elements.mode.value = m;
  show(form);
  hide();
  last = null;
  update();
  form.scrollIntoView({ block: "start" });
  form.querySelector("input:checked").focus();
}

wire(form, update);
form.addEventListener("submit", verify);
document.addEventListener("click", (e) => {
  const b = e.target.closest("[data-copy]");
  if (b) copy(b);
});
document.getElementById("download").addEventListener("click", download);
document.getElementById("again").addEventListener("click", again);
say("Loading the verifier…", "busy");
