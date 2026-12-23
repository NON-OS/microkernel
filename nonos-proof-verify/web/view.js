// NONOS Operating System (AGPL-3.0-or-later)
// The report on screen. Every word of a verdict comes from the v1 JSON the
// module printed; nothing here can turn a result into a better one.

const ICONS = {
  verified: "M20 6 9 17l-5-5",
  failed: "M18 6 6 18M6 6l12 12",
  "could-not-check": "M12 9v4m0 4h.01M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z",
};

const $ = (id) => document.getElementById(id);
const el = (tag, cls, text) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
};
const shellQuote = (s) => /^[\w@%+=:,./-]+$/.test(s) ? s : "'" + s.replace(/'/g, "'\\''") + "'";

// The proof forms of check.rs `Proof::tag`, worded as the text report words them.
const PROOF = {
  stark: ["Merkle path and STARK proof", "path and STARK", "paths and STARK"],
  native: ["Native path: folds to the native enrolment root", "native path", "native paths"],
  "path-only": ["Path only: a development trailer, no STARK, never a release", "development path", "development paths"],
};

function proofs(results) {
  const n = {};
  for (const r of results) n[r.proof] = (n[r.proof] || 0) + 1;
  return Object.entries(n).map(([tag, k]) => `${k} ${(PROOF[tag] || [, tag, tag])[k === 1 ? 1 : 2]}`).join(", ");
}

function headline(report, stderr) {
  const n = report.results.length;
  const count = (w) => report.results.filter((r) => r.verdict === w).length;
  if (report.verdict === "verified") {
    return [n === 1 ? "Verified" : `Verified: all ${n}`,
      report.mode === "device" ? "The device STARK proof verifies under the roots in the entry."
        : report.release ? `Under a release root: ${proofs(report.results)}.`
        : report.root && !report.root.release ? "Under a development root, not a release."
        : "Development trailers with no STARK proof, not a release."];
  }
  if (report.verdict === "failed") {
    return [`Failed: ${count("failed")} of ${n} refused`, report.refusal || (report.mode === "device"
      ? "A device entry did not verify." : "A refused trailer is not enrolled under this root for what was given.")];
  }
  return ["Could not check", (report.refusal || stderr || `${count("could-not-check")} of ${n} could not be checked`)
    + ". Nothing here is verified."];
}

function meta(report, code, ms) {
  const items = [[`exit ${code}`], [`${ms} ms`]];
  if (report.mode) items.unshift([report.mode]);
  if (report.verdict === "verified" && report.mode !== "device") {
    items.push(report.release ? ["release root"] : ["not a release", "dev"]);
  }
  if (report.transcript) items.push([`transcript: ${report.transcript.slots} slots`]);
  return items.map(([t, c]) => el("li", c, t));
}

function detail(x) {
  if (x.kind === "device") return x.reason;
  if (x.verdict === "verified") return (PROOF[x.proof] || [x.proof])[0];
  if (x.verdict === "failed") return `${x.stage} [${x.code}]: ${x.reason}`;
  return x.reason;
}

function row(x) {
  const li = el("li");
  const id = el("div");
  id.append(el("span", "name", x.entry || x.trailer));
  const slot = x.slot === null ? (x.kind === "device" ? "device" : "") : `${x.kind || "slot"} ${x.slot}`;
  if (slot) id.append(el("span", "slot", slot));
  const label = x.verdict === "could-not-check" ? "could not check" : x.verdict;
  li.append(id, el("span", "pill " + x.verdict, label));
  const d = el("div", "detail", detail(x));
  const pairs = [];
  if (x.caps) pairs.push(["caps", x.caps]);
  if (x.device) {
    const v = x.device;
    pairs.push(["boot root", v.boot_root + (v.boot_root_note ? ` (${v.boot_root_note})` : "")],
      ["kernel root", v.kernel_root + (v.kernel_root_note ? ` (${v.kernel_root_note})` : "")],
      ["device root", v.device_root], ["depth", v.depth], ["scope", v.scope], ["context", v.context], ["tag", v.tag]);
  }
  if (pairs.length) {
    const dl = el("dl");
    for (const [k, v] of pairs) dl.append(el("dt", "", k), el("dd", "", String(v)));
    d.append(dl);
  }
  li.append(d);
  return li;
}

export function render({ code, report, args, stderr, ms }) {
  const [head, sub] = headline(report, stderr);
  $("verdict").className = "verdict " + report.verdict;
  $("verdict-icon").setAttribute("d", ICONS[report.verdict] || ICONS["could-not-check"]);
  $("verdict-head").textContent = head;
  $("verdict-sub").textContent = sub;
  $("verdict-meta").replaceChildren(...meta(report, code, ms));
  const r = report.root;
  $("root-box").hidden = !r;
  if (r) {
    $("root-hex").textContent = r.hex;
    $("root-note").textContent = r.release ? `The release ${r.name} (${r.file})` : "A development root, not a release";
  }
  $("rows").replaceChildren(...report.results.map(row));
  $("json").textContent = JSON.stringify(report, null, 2);
  $("cmd").textContent = ["nonos-proof-verify", ...args].map(shellQuote).join(" ");
  const out = $("out");
  out.hidden = false;
  out.focus({ preventScroll: true });
  out.scrollIntoView({ behavior: matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth", block: "start" });
}

export function hide() {
  $("out").hidden = true;
  $("rows").replaceChildren();
  $("verdict").className = "verdict";
}
