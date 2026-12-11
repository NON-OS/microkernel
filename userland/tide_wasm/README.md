# tide_wasm

Tide in a browser tab: `tide_engine` and `tide_text` built for
`wasm32-unknown-unknown` with simd128, behind plain exported functions
over linear memory, so a page and node load one module.

| Export | Does |
|---|---|
| `tide_alloc(len)` | `len` bytes the caller fills, for the model or the text |
| `tide_load(ptr, len)` | the GGUF model in those bytes; 0, or the step that refused it |
| `tide_chat(ptr, len)` | a user message in the chat template of the file; the first token |
| `tide_ids(ptr, n)` | a run from `n` token ids; the first token |
| `tide_next()` | the next token; -1 at the end of the context or of a chat turn |
| `tide_piece(token, out, cap)` | the text of `token` |

Each step runs on the calling thread, on the class `kernels::best` gives
the build (`Wasm128` with simd128, its integer block sums sixteen bytes at
a time), and greedy sampling picks each token, so a run gives the
native scalar tokens bit for bit. `web/tide.js` wraps the exports
(`Tide.load`, a `chat` generator of text pieces); `web/index.html` asks a
question, and with `?bench` times decode on fixed ids.

## Build and check

```sh
cd userland/tide_wasm
RUSTFLAGS="-C target-feature=+simd128" \
  cargo build --release --target wasm32-unknown-unknown
./check.sh MODEL.gguf            # the wasm tokens against tide-run scalar
node run.mjs target/wasm32-unknown-unknown/release/tide_wasm.wasm MODEL.gguf "Hello" 40
```

## The model

SmolLM2-135M-Instruct, Q4_K_M (`bartowski/SmolLM2-135M-Instruct-GGUF`),
105 454 432 bytes, SHA-256
`2e8040ceae7815abe0dcb3540b9995eaa1fa0d2ca9e797d0a635ae4433c68c2d`,
Apache-2.0 (`HuggingFaceTB/SmolLM2-135M-Instruct`). It is served beside
the page with its licence, not kept in this tree.

## Measured

On an x86-64 KVM guest (Xeon @ 2.10GHz), ids 1,2,3,4 then 32 tokens, the
same tokens as `tide-run` on the scalar class:

| Runtime | Decode, tokens per second |
|---|---|
| native scalar, one thread | 13.0 |
| node 22, wasm scalar | 5.6 to 6.5 |
| node 22, wasm simd128 (`Wasm128`) | 18.9 to 19.1 |
| Chromium (Playwright), wasm scalar | 5.7 to 6.1 |
| Chromium (Playwright), wasm simd128 | 14.3 to 17.0 |
