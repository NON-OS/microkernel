// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
// The tokens the wasm build gives, one line as tide-run prints them:
// node run.mjs MODULE.wasm MODEL.gguf IDS N, IDS comma-separated token
// ids, or any other text as a user message, whose reply is printed too.
import { readFileSync } from "node:fs";
import { availableParallelism } from "node:os";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";

// A threaded module (one that imports its memory) runs on shared memory
// with a worker per spare core, each an instance on its own stack.
if (!isMainThread) {
  const { module, memory, stack, tls } = workerData;
  const w = (await WebAssembly.instantiate(module, { env: { memory } })).exports;
  w.__stack_pointer.value = stack;
  w.__wasm_init_tls(tls);
  parentPort.postMessage("ready");
  w.tide_worker();
}

const [wasmPath, modelPath, ids, n] = process.argv.slice(2);
const module = new WebAssembly.Module(readFileSync(wasmPath));
const shared = WebAssembly.Module.imports(module).some((i) => i.kind === "memory");
const memory = shared ? new WebAssembly.Memory({ initial: 256, maximum: 32768, shared: true }) : undefined;
const x = (await WebAssembly.instantiate(module, shared ? { env: { memory } } : {})).exports;
const mem = memory ?? x.memory;
const workers = shared ? Number(process.env.TIDE_THREADS ?? availableParallelism()) - 1 : 0;
for (let i = 0; i < workers; i++) {
  const STACK = 1 << 20;
  const stack = x.tide_alloc(STACK) + STACK;
  const tls = x.tide_alloc(x.__tls_size.value + x.__tls_align.value);
  const aligned = Math.ceil(tls / x.__tls_align.value) * x.__tls_align.value;
  const w = new Worker(new URL(import.meta.url), { workerData: { module, memory, stack, tls: aligned } });
  await new Promise((r) => w.once("message", r));
  w.unref();
}
const model = readFileSync(modelPath);
const at = x.tide_alloc(model.length);
new Uint8Array(mem.buffer, at, model.length).set(model);
const loaded = x.tide_load(at, model.length);
if (loaded !== 0) throw new Error(`not a model Tide runs: step ${loaded}`);
const raw = /^[0-9]+(,[0-9]+)*$/.test(ids);
const bytes = new TextEncoder().encode(ids);
const prompt = raw ? ids.split(",").map(Number) : [...bytes];
const p = x.tide_alloc(4 * prompt.length);
const t0 = performance.now();
let first;
if (raw) {
  new Uint32Array(mem.buffer, p, prompt.length).set(prompt);
  first = x.tide_ids(p, prompt.length);
} else {
  new Uint8Array(mem.buffer, p, bytes.length).set(bytes);
  first = x.tide_chat(p, bytes.length);
}
const out = [Number(first)];
const t1 = performance.now();
while (out.length < Number(n)) {
  const t = Number(x.tide_next());
  if (t < 0) break;
  out.push(t);
}
const t2 = performance.now();
console.log("out " + out.join(" "));
if (!raw) {
  const buf = x.tide_alloc(256);
  const text = out.map((t) => new Uint8Array(mem.buffer, buf, x.tide_piece(t, buf, 256)).slice());
  console.log(new TextDecoder().decode(Buffer.concat(text)));
}
const rate = ((out.length - 1) / ((t2 - t1) / 1000)).toFixed(2);
console.log(`prefill ${raw ? prompt.length : "chat"} tokens ${((t1 - t0) / 1000).toFixed(3)}s; decode ${out.length - 1} tokens (${rate} tok/s)`);
