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
//! Weight rows for timing kernels: bytes that read as blocks of a format,
// Tide in a page: load the module and a GGUF model, then stream a reply.
//
//   const tide = await Tide.load("tide_wasm.wasm", "model.gguf");
//   for (const piece of tide.chat("What is the capital of France?")) show(piece);
//
// Each token is computed when the loop asks for it, on the calling thread.

export class Tide {
  static async load(wasmUrl, modelUrl) {
    const [{ instance }, model] = await Promise.all([
      WebAssembly.instantiateStreaming(fetch(wasmUrl), {}),
      fetch(modelUrl).then((r) => r.arrayBuffer()),
    ]);
    const x = instance.exports;
    const at = x.tide_alloc(model.byteLength);
    new Uint8Array(x.memory.buffer, at, model.byteLength).set(new Uint8Array(model));
    const step = x.tide_load(at, model.byteLength);
    if (step !== 0) throw new Error(`tide: not a model Tide runs (step ${step})`);
    return new Tide(x);
  }

  constructor(x) {
    this.x = x;
    this.buf = x.tide_alloc(256);
    this.decoder = new TextDecoder();
  }

  /// The reply to `text`, a piece of text at a time.
  *chat(text) {
    const bytes = new TextEncoder().encode(text);
    const p = this.x.tide_alloc(bytes.length || 1);
    new Uint8Array(this.x.memory.buffer, p, bytes.length).set(bytes);
    yield* this.#run(this.x.tide_chat(p, bytes.length));
  }

  /// The tokens after `ids`, `n` at most, as numbers.
  ids(ids, n) {
    const p = this.x.tide_alloc(4 * ids.length);
    new Uint32Array(this.x.memory.buffer, p, ids.length).set(ids);
    const out = [Number(this.x.tide_ids(p, ids.length))];
    while (out.length < n && out[out.length - 1] >= 0) out.push(Number(this.x.tide_next()));
    return out.filter((t) => t >= 0);
  }

  *#run(first) {
    for (let t = Number(first); t >= 0; t = Number(this.x.tide_next())) {
      const n = this.x.tide_piece(t, this.buf, 256);
      const piece = this.decoder.decode(new Uint8Array(this.x.memory.buffer, this.buf, n), { stream: true });
      if (piece) yield piece;
    }
  }
}
