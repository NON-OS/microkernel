# Tide operations

This page is for someone building, testing or measuring Tide. Every
figure carries the commit, the machine and the command that produced it.

## Build

| What | Command |
|---|---|
| The engine and its tests on a host | `cargo test --release` in `userland/tide_engine_proofs` |
| The host bench programs | `cargo build --release` in `userland/tide_bench` |
| The capsule | `nonos-mk/capsule.mk` for `x86_64-nonos-user` and `aarch64-nonos-user` |

The engine is `no_std`; the proofs and the bench run it under `std` with
host threads, and the capsule with its own crew.

## Test

`tide_engine_proofs` runs on any host and covers every kernel class the
CPU has. On an aarch64 build it runs under QEMU user mode; SME needs
QEMU 9.2 (`-cpu max`), since 8.2.2 writes the 4-way outer product sums
to the wrong tile elements.

```mermaid
flowchart LR
    proofs[tide_engine_proofs] -->|every class against scalar| classes[kernels]
    proofs -->|batch against single rows| matmul[forward]
    proofs -->|streamed against resident| tide[tide::wave]
    proofs -->|replay of records| receipts[engine receipts]
    bench[tide_bench] -->|tokens and tok/s| llama[llama.cpp on the same GGUF]
    ladder[tools/nonos_tide_ladder] -->|booted image under QEMU or on hardware| gates[gate rows]
```

## Run on a host

`tide-run MODEL TOKENS N [THREADS [CLASS [streamed]]]` prefills the
comma-separated token ids, decodes N tokens greedily and prints the
tokens, the class and the time of each phase. CLASS is one of `scalar`,
`avx2`, `avx512`, `vnni`, `amx`, `neon`, `dot`, `sme`, or `best`.

The other programs: `tide-wave` (a streamed wave and its memory),
`tide-spec` (speculative waves), `tide-kv` (cache widths), `tide-det`
and `tide-replay` (deterministic receipts and their jury), `tide-agents`
(hibernation), `tide-chat` (the interactive lane), `tide-fit` and
`tide-prune` (fitted and pruned mixtures), `tide-kernels` and
`tide-roofline` (kernel and memory rates), `tide-tok`, `tide-install`.

## Measure against llama.cpp

Machine: a 4-vCPU cloud Xeon at 2.1 GHz (AVX-512, VNNI and AMX, 4 cores,
1 thread each), Linux 6.18, nothing else running in the container. Model:
`qwen2.5-coder-1.5b-instruct-q4_k_m.gguf`, SHA-256 `cc324af0...` as
`userland/tide_engine/MODELS.md` pins it. llama.cpp at commit `00af635`,
built with `GGML_NATIVE`.

| Commands | |
|---|---|
| Tide decode | `tide-run MODEL 100,...,115 65 THREADS`, 64 decoded tokens |
| Tide prefill | `tide-run MODEL 100,...,227 1 THREADS`, 128 prompt tokens |
| llama.cpp | `llama-bench -m MODEL -t 1,4 -p 0 -n 64 -r 3`, and `-p 128 -n 0` |

Decode, three runs each, class `best` (AMX):

| Threads | Tide tok/s | llama.cpp tok/s |
|---|---|---|
| 1 | 6.2 to 6.9 | 6.57 |
| 4 | 16.0 to 17.5 | 19.10 |

On the `avx2` class at commit f3593776a, Tide decodes 5.0 to 5.7 tok/s on
one thread and 14.5 to 15.4 on four.

Prefill of 128 tokens at commit 63fb01428, four threads: Tide about
100 tok/s, llama.cpp 247. On this host prefill is bound by the per-row
scaling around the AMX tile products and by attention, not by the tile
unit: from their count at the unit rate of 512 byte products a cycle,
the tile products of a 384-token prefill take about 0.1 s of its 3.5 s.

Bits do not change with speed work: the outputs of every class are held to
scalar by `tide_engine_proofs`, so a faster kernel prints the same tokens.

## Measure on a booted image

`tools/nonos_tide_ladder` boots a NØNOS image with the capsule on each
tier (`abi/engine.toml` `[tiers_v1]`: 4g, 8g, 16g, 32g, 64g), runs the
gate sessions and records tokens, receipts, tok/s and memory as gate
rows. Figures on this page are from a Linux host; the release figures
are those of the ladder, listed in `docs/release/0.9.4-tide-ladder.md`.

## Not yet shown

- Decode at four threads reaching the figure of llama.cpp on this host.
- Prefill at the figure of llama.cpp on any class.
- ARM speeds: NEON, dot and SME are measured only under QEMU, which says
  nothing of the speed of a real core.
