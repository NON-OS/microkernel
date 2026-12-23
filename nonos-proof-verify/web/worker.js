// NONOS Operating System (AGPL-3.0-or-later)
// The verifier runs here, off the page thread: a STARK check takes long enough
// to freeze the tab, and a frozen tab reads as a hung or failed check.

import { load } from "./npv.mjs";

const ready = fetch("nonos_proof_verify_wasm.wasm").then(async (r) => {
  if (!r.ok) throw new Error("nonos_proof_verify_wasm.wasm: " + r.status);
  return load(new Uint8Array(await r.arrayBuffer()));
});

ready.then(() => postMessage({ ready: true }), (e) => postMessage({ ready: false, error: e.message }));

onmessage = async ({ data }) => {
  try {
    const npv = await ready;
    const t0 = performance.now();
    const out = npv.run(data.files, data.args);
    postMessage({ id: data.id, out, ms: Math.round(performance.now() - t0) });
  } catch (e) {
    postMessage({ id: data.id, error: e.message });
  }
};
