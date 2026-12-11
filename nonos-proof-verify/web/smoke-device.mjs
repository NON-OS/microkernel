// NONOS Operating System (AGPL-3.0-or-later)
// Compare native and browser device reports over identical files.

import { basename, dirname, join, resolve } from "node:path";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { request } from "./npv.mjs";

export async function checkDevice(same, check, entry, npv, cli) {
  const temp = mkdtempSync(join(tmpdir(), "nonos-device-"));
  try {
    writeFileSync(join(temp, "entry"), "NZKDPRF1");
    const refused = same(temp, ["entry"], ["device", "--json", "entry"], 2, "short device entry");
    check(refused.results[0].reason === "invalid NZKDPRF1 device entry", "device format refusal");
    await checkBoundedPageRead(temp, check, npv, cli);
  } finally { rmSync(temp, { recursive: true }); }
  if (entry) {
    const path = resolve(entry);
    const name = basename(path);
    const good = same(dirname(path), [name], ["device", "--json", "--", name], 0, "device proof");
    check(good.results[0].proof === "stark" && !good.release, "device proof under supplied roots");
    same(dirname(path), [name], ["device", "--json", "--nonce", "00".repeat(32), "--", name],
      1, "wrong device context");
  }
}


async function checkBoundedPageRead(temp, check, npv, cli) {
  const name = "large-entry";
  const bytes = new Uint8Array(2 << 20);
  writeFileSync(join(temp, name), bytes);
  const entry = Object.assign(new Blob([bytes]), { name });
  const doc = { mode: { value: "device" }, nonce: { value: "" }, "device-entries": { files: [entry] } };
  const page = await request(id => doc[id] ?? { files: [] });
  const args = ["device", "--json", ...page.args.slice(1)];
  check(page.files.get(name).length === (1 << 20) + 1, "page reads only enough to refuse an oversized entry");
  const browser = npv.run(page.files, args);
  check(browser.code === 2, "oversized page entry: could not check");
  if (cli) {
    const native = cli(temp, args);
    check(native.code === browser.code && native.stdout === browser.stdout, "oversized page entry: identical report");
  }
}
