// NONOS Operating System (AGPL-3.0-or-later)
// The page: the form becomes the command line arguments and its files, the
// module runs them, and the v1 JSON report it prints is what is shown. The
// page decides nothing about a proof itself.

import { load, request } from "./npv.mjs";

const $ = (id) => document.getElementById(id);
let npv = null;

function showFor(mode) {
  for (const el of document.querySelectorAll("[data-for]")) {
    el.classList.toggle("hidden", !el.dataset.for.split(" ").includes(mode));
  }
}

const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
const shellQuote = (s) => /^[\w@%+=:,./-]+$/.test(s) ? s : "'" + s.replace(/'/g, "'\\''") + "'";

// The proof forms of check.rs `Proof::tag`, worded as the text report words them.
const PROOF = { stark: "path and STARK", native: "native path", "path-only": "path only (development, no STARK)" };

function render(code, report, args, stderr) {
  const v = report.verdict;
  const n = report.results.length;
  const counts = (w) => report.results.filter((r) => r.verdict === w).length;
  const box = $("verdict");
  box.className = v;
  let head, sub;
  if (v === "verified") {
    head = `Verified: ${n} of ${n}`;
    sub = report.mode === "device" ? "The device STARK proof verifies under the roots in the entry."
      : report.release ? "Under a release root, every trailer a STARK proof or a native path."
      : (report.root && !report.root.release) ? "Development root, not a release."
      : "Development trailers (no STARK), not a release.";
  } else if (v === "failed") {
    head = `Failed: ${counts("failed")} of ${n} refused`;
    sub = report.refusal || (report.mode === "device"
      ? "A device entry did not verify." : "A refused trailer is not enrolled under this root for what was given.");
  } else {
    head = "Could not check";
    sub = (report.refusal || stderr || `${counts("could-not-check")} of ${n} could not be checked`) + ". Nothing here is verified.";
  }
  box.innerHTML = `${esc(head)} <span class="kv">(exit ${code})</span><small>${esc(sub)}</small>`;
  const r = report.root;
  $("root-line").innerHTML = r
    ? `root ${esc(r.hex)}<br>${r.release ? "the release " + esc(r.name) + " (" + esc(r.file) + ")" : "development root, not a release"}`
      + (report.transcript ? `<br>transcript: ${report.transcript.slots} slots, root reproduced` : "")
    : "";
  $("rows").innerHTML = report.results.map((x) => {
    const what = x.kind === "device" ? x.reason : x.verdict === "verified" ? PROOF[x.proof] || x.proof
      : x.verdict === "failed" ? `${x.stage} [${x.code}]: ${x.reason}` : x.reason;
    const label = x.verdict === "could-not-check" ? "could not check" : x.verdict;
    const slot = x.slot === null ? (x.kind === "device" ? "device" : "") : `${x.kind || ""} ${x.slot}`;
    const device = x.device ? deviceDetails(x.device) : "";
    return `<tr><td class="kv">${esc(x.entry || x.trailer)}</td><td>${esc(slot)}</td><td class="v-${x.verdict}">${esc(label)}</td><td>${esc(what)}`
      + (x.caps ? `<br><span class="kv">caps ${esc(x.caps)}</span>` : "") + device + `</td></tr>`;
  }).join("");
  $("json").textContent = JSON.stringify(report, null, 1);
  $("cmd").textContent = ["nonos-proof-verify", ...args].map(shellQuote).join(" ");
  $("out").classList.remove("hidden");
}

function deviceDetails(d) {
  const values = [["boot root", d.boot_root, d.boot_root_note], ["kernel root", d.kernel_root, d.kernel_root_note],
    ["device root", d.device_root], ["depth", d.depth], ["scope", d.scope], ["context", d.context], ["tag", d.tag]];
  return values.map(([label, value, note]) => `<br><span class="kv">${esc(label)} ${esc(value)}</span>`
    + (note ? ` (${esc(note)})` : "")).join("");
}

async function verify() {
  $("go").disabled = true;
  // A result on screen is only ever that of this run: the last one goes first.
  $("out").classList.add("hidden");
  $("verdict").className = "";
  $("verdict").textContent = "";
  $("rows").textContent = "";
  $("status").textContent = "checking…";
  try {
    const { files, args } = await request($);
    const t0 = performance.now();
    // --json goes before any "--", past which every argument is a file.
    const out = npv.run(files, [args[0], "--json", ...args.slice(1)]);
    const ms = Math.round(performance.now() - t0);
    render(out.code, JSON.parse(out.stdout), args, out.stderr.trim());
    $("status").textContent = `${ms} ms`;
  } catch (e) {
    $("status").textContent = "error: " + e.message;
  } finally {
    $("go").disabled = false;
  }
}

$("mode").addEventListener("change", (e) => showFor(e.target.value));
$("go").addEventListener("click", verify);
$("show-json").addEventListener("click", () => $("json").classList.toggle("hidden"));
$("show-cmd").addEventListener("click", () => $("cmd").classList.toggle("hidden"));
showFor($("mode").value);

(async () => {
  try {
    const r = await fetch("nonos_proof_verify_wasm.wasm");
    if (!r.ok) throw new Error("nonos_proof_verify_wasm.wasm: " + r.status);
    npv = await load(new Uint8Array(await r.arrayBuffer()));
    $("go").disabled = false;
  } catch (e) {
    $("status").textContent = "the verifier did not load: " + e.message;
  }
})();
