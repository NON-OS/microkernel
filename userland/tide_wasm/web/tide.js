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
// Tide in a page: load the module and a GGUF model, then stream a reply.
//
//   const tide = await Tide.load("tide_wasm.wasm", "model.gguf");
//   for (const piece of tide.chat("What is the capital of France?")) show(piece);
//
// Each token is computed when the loop asks for it, on the calling thread.

export class Tide {
  static async load(wasmUrl, modelUrl) {
    const [module, model] = await Promise.all([
      WebAssembly.compileStreaming(fetch(wasmUrl)),
      fetch(modelUrl).then((r) => r.arrayBuffer()),
    ]);
    // A threaded module imports its memory: shared, it needs a page that
    // is cross-origin isolated, with a worker per spare core beside it.
    const shared = WebAssembly.Module.imports(module).some((i) => i.kind === "memory");
    if (shared && !globalThis.crossOriginIsolated) throw new Error("tide: threads need cross-origin isolation");
    const memory = shared ? new WebAssembly.Memory({ initial: 256, maximum: 32768, shared: true }) : undefined;
    const x = (await WebAssembly.instantiate(module, shared ? { env: { memory } } : {})).exports;
    const mem = memory ?? x.memory;
    for (let i = 0; shared && i < (navigator.hardwareConcurrency || 2) - 1; i++) await worker(x, module, memory);
    const at = x.tide_alloc(model.byteLength);
    new Uint8Array(mem.buffer, at, model.byteLength).set(new Uint8Array(model));
    const step = x.tide_load(at, model.byteLength);
    if (step !== 0) throw new Error(`tide: not a model Tide runs (step ${step})`);
    return new Tide(x, mem);
  }

  constructor(x, mem) {
    this.x = x;
    this.mem = mem;
    this.buf = x.tide_alloc(256);
    this.decoder = new TextDecoder();
  }

  /// The reply to `text`, a piece of text at a time.
  *chat(text) {
    const bytes = new TextEncoder().encode(text);
    const p = this.x.tide_alloc(bytes.length || 1);
    new Uint8Array(this.mem.buffer, p, bytes.length).set(bytes);
    yield* this.#run(this.x.tide_chat(p, bytes.length));
  }

  /// The tokens after `ids`, `n` at most, as numbers.
  ids(ids, n) {
    const p = this.x.tide_alloc(4 * ids.length);
    new Uint32Array(this.mem.buffer, p, ids.length).set(ids);
    const out = [Number(this.x.tide_ids(p, ids.length))];
    while (out.length < n && out[out.length - 1] >= 0) out.push(Number(this.x.tide_next()));
    return out.filter((t) => t >= 0);
  }

  *#run(first) {
    for (let t = Number(first); t >= 0; t = Number(this.x.tide_next())) {
      const n = this.x.tide_piece(t, this.buf, 256);
      const piece = this.decoder.decode(new Uint8Array(this.mem.buffer, this.buf, n).slice(), { stream: true });
      if (piece) yield piece;
    }
  }
}

/// One worker on its own stack and thread-local block, parked once ready.
async function worker(x, module, memory) {
  const STACK = 1 << 20;
  const stack = x.tide_alloc(STACK) + STACK;
  const align = x.__tls_align.value;
  const tls = Math.ceil(x.tide_alloc(x.__tls_size.value + align) / align) * align;
  const w = new Worker(new URL("worker.js", import.meta.url), { type: "module" });
  const ready = new Promise((r) => (w.onmessage = r));
  w.postMessage({ module, memory, stack, tls });
  await ready;
}
