# tide_bench

Tide on a Linux host: the thread pool and model loader the bench
programs share, and the programs that measure the engine and compare it
with llama.cpp. The engine is the same `no_std` crate the capsule runs,
so a host measurement measures the engine.

## Library

- `Threads`: the pool (`tide_engine::pool::Pool`) on OS threads.
- `Loaded` and `Streamed`: a model held in memory or read layer by layer.
- `class`: CPU classes by name, and what Linux must grant or report
  (AMX tile state, Arm hwcaps, the L2 size) declared to the engine.
- `kept`: the global allocator, which keeps freed large buffers for the
  next layer.

## Programs

| Program | Measures |
|---|---|
| `tide-run` | Prefill and decode tokens per second of one prompt, any class and thread count. |
| `tide-kernels` | Each class kernels on cache-resident rows, one row and a wave. |
| `tide-drive` | What the drive under a model reads with O_DIRECT, and its model, for B-7. |
| `tide-fork` | The time to fork a 32k-position KV cache and the bytes the fork copied (row TH-1). |
| `tide-roofline` | the read of the machine bandwidth (a stream test) against the reads of decode. |
| `tide-peak` | One core clock and the byte multiplier rate of each x86 class, the limit of the tile kernels of the prefill. |
| `tide-wave` | Many sessions through one forward pass. |
| `tide-agents`, `tide-chat` | Agents on one model, with and without a chat lane beside them. |
| `tide-det`, `tide-replay` | Receipts of runs, and their replay on another class. |
| `tide-spec` | Speculative waves with a draft model. |
| `tide-fit`, `tide-prune`, `tide-kv` | A fitted or pruned mixture, and what a cache width costs. |
| `tide-tok`, `tide-install` | the tokens of a file; a model file put in place. |

```sh
cd userland/tide_bench && cargo build --release
./target/release/tide-run MODEL 100,200,300 128 4 vnni
cargo test --release
```

Speed figures come from interleaved runs against llama.cpp, in the same
loop on the same machine; the current figures for each class are in
[measured.md](../../docs/userland/tide/measured.md).
