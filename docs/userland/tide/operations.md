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

Machine: an x86-64 KVM guest, Xeon at 2.1 GHz with AVX-512, VNNI and AMX,
4 vCPUs, Linux 6.18. Model: `qwen2.5-coder-1.5b-instruct-q4_k_m.gguf`,
SHA-256 `cc324af0...` as `userland/tide_engine/MODELS.md` pins it.
llama.cpp at commit `00af635`, built three ways so each Tide class meets
the build for the same instructions: AVX2 alone (`GGML_NATIVE=OFF`, AVX,
AVX2, FMA, F16C), AVX-512 with VNNI and no AMX, and native with AMX.

| Commands | |
|---|---|
| Tide prefill and first token | `tide-run MODEL TOKENS 2 4 CLASS`, TOKENS N comma-separated ids |
| Tide decode | `tide-run MODEL 100,200,300,400 128 4 CLASS` |
| llama.cpp prefill | `llama-bench -m MODEL -p N -n 0 -t 4 -r 1` |
| llama.cpp decode | `llama-bench -m MODEL -p 0 -n 128 -t 4 -r 1` |

Every figure is from interleaved pairs, Tide then llama.cpp in one loop,
three pairs at least, so drift on the host falls on both. A speed change
is kept only on a mean win over the code before it, with the same bits;
[measured.md](measured.md) lists each, kept or set aside.

Time to first token is `tide-run` prefill time: the prompt forward
pass, the last row logits and the greedy sample. `llama-bench` prompt
pass computes the last row logits alone, so its time for N tokens is
the same span. Seconds at commit 15dcc97671, Tide against llama.cpp:

| Class | 128 tokens | 512 tokens | 2048 tokens |
|---|---|---|---|
| avx2 | 1.364 / 1.339 | 4.987 / 5.446 | 20.94 / 24.44 |
| vnni | 0.885 / 1.038 | 3.414 / 3.790 | 14.31 / 15.59 |
| amx | 0.595 / 0.603 | 2.231 / 2.176 | 10.93 / 11.04 |

Prefill and decode against llama.cpp, class by class, are in
[docs/release/0.9.4/ai.md](../../release/0.9.4/ai.md) (B-1, B-2, B-3).

Bits do not change with speed work: the outputs of every class are held to
scalar by `tide_engine_proofs`, so a faster kernel prints the same tokens.

## Measure on a booted image

`tools/nonos_tide_ladder` boots a NØNOS image with the capsule on each
tier (`abi/engine.toml` `[tiers_v1]`: 4g, 8g, 16g, 32g, 64g), runs the
gate sessions and records tokens, receipts, tok/s and memory as gate
rows. Figures on this page are from a Linux host; the release figures
are those of the ladder, listed in `docs/release/0.9.4-tide-ladder.md`.

## Not yet shown

- Time to first token below llama.cpp on AVX2 at 128 tokens and AMX at
  512, each now within noise of it.
- ARM speeds: NEON, dot and SME are measured only under QEMU, which says
  nothing of the speed of a real core.
