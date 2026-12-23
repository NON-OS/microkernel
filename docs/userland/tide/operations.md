# Tide operations

This page is for someone building, testing or measuring Tide. Every
figure carries the commit, the machine and the command that produced it.

## Build

| What | Command |
|---|---|
| The engine and its tests on a host | `cargo test --release` in `userland/tide_engine_proofs` ([`tide_engine_proofs/README.md:31`](../../../userland/tide_engine_proofs/README.md#L31 "cargo")) |
| The host bench programs | `cargo build --release` in `userland/tide_bench` ([`tide_bench/Cargo.toml:36`](../../../userland/tide_bench/Cargo.toml#L36 "tide-run")) |
| The capsule | `nonos-mk/capsule.mk` for `x86_64-nonos-user` and `aarch64-nonos-user` ([`capsule_tide/Capsule.mk:42`](../../../userland/capsule_tide/Capsule.mk#L42 "capsule.mk"), [`nonos-mk/capsule.mk:74`](../../../nonos-mk/capsule.mk#L74 "aarch64-nonos-user")) |

The engine is `no_std`; the proofs and the bench run it under `std` with
host threads, and the capsule with its own crew
([`src/lib.rs:20`](../../../userland/tide_engine/src/lib.rs#L20 "no_std"), [`src/workers.rs:34`](../../../userland/capsule_tide/src/workers.rs#L34 "MOST")).

## Test

`tide_engine_proofs` runs on any host and covers every kernel class the
CPU has ([`tide_engine_proofs/README.md:18`](../../../userland/tide_engine_proofs/README.md#L18 "scalar")). On an aarch64
build it runs under QEMU user mode; SME needs QEMU 9.2 or later with
`-cpu max,sme=on,sme-default-vector-length=64`
([`tide_engine_proofs/README.md:32`](../../../userland/tide_engine_proofs/README.md#L32 "QEMU"),
[`tide_engine_proofs/README.md:34`](../../../userland/tide_engine_proofs/README.md#L34 "sme-default-vector-length")), since 8.2.2 writes the 4-way the sums of outer product to the wrong tile
elements. Under QEMU 11.1.2 the proofs pass 157 of 157 with SME on.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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
tokens, the class and the time of each phase
([`bin/tide_run.rs:16`](../../../userland/tide_bench/src/bin/tide_run.rs#L16 "tide-run")); after `streamed` it
takes the budgets and reads of [design-wave.md](design-wave.md). CLASS is
one of `scalar`, `avx2`, `avx512`, `vnni`, `amx`, `neon`, `dot`, `sme`,
`wasm128`, or `best` ([`src/class.rs:21`](../../../userland/tide_bench/src/class.rs#L21 "NAMES"),
[`bin/tide_run.rs:80`](../../../userland/tide_bench/src/bin/tide_run.rs#L80 "best")).

The other programs: `tide-wave` (a streamed wave and its memory),
`tide-spec` (speculative waves), `tide-kv` (cache widths), `tide-det`
and `tide-replay` (deterministic receipts and their jury), `tide-agents`
(hibernation), `tide-chat` (the interactive lane), `tide-fit` and
`tide-prune` (fitted and pruned mixtures), `tide-kernels` and
`tide-roofline` (kernel and memory rates), `tide-tok`, `tide-install`,
among others ([`tide_bench/Cargo.toml:40`](../../../userland/tide_bench/Cargo.toml#L40 "tide-wave")).

## Measure against llama.cpp

Machine: an x86-64 KVM guest, Xeon at 2.1 GHz with AVX-512, VNNI and AMX,
4 vCPUs, Linux 6.18. Model: `qwen2.5-coder-1.5b-instruct-q4_k_m.gguf`,
SHA-256 `cc324af0...` as `userland/tide_engine/MODELS.md` pins it
([`tide_engine/MODELS.md:40`](../../../userland/tide_engine/MODELS.md#L40 "qwen2.5-coder-1.5b-instruct-q4_k_m.gguf")).
llama.cpp at commit `00af635`, built four ways so each Tide class meets
the build for the same instructions: AVX2 alone (`GGML_NATIVE=OFF`, AVX,
AVX2, FMA, F16C), AVX-512 without VNNI (`GGML_AVX512=ON`,
`GGML_AVX512_VNNI=OFF`), AVX-512 with VNNI and no AMX, and native with
AMX.

| Commands | |
|---|---|
| Tide prefill and first token | `tide-run MODEL TOKENS 2 4 CLASS`, TOKENS N comma-separated ids |
| Tide decode | `tide-run MODEL 100,200,300,400 128 4 CLASS` |
| llama.cpp prefill | `llama-bench -m MODEL -p N -n 0 -t 4 -r 1` |
| llama.cpp decode | `llama-bench -m MODEL -p 0 -n 128 -t 4 -r 1` |

Every figure is from interleaved pairs, Tide then llama.cpp in one loop,
three pairs at least, so drift on the host falls on both
([`tide_bench/README.md:40`](../../../userland/tide_bench/README.md#L40 "interleaved")).

Time to first token is `tide-run` prefill time: the prompt forward
pass, the last row logits and the greedy sample
([`bin/tide_run.rs:54`](../../../userland/tide_bench/src/bin/tide_run.rs#L54 "prefill")). `llama-bench` prompt
pass computes the last row logits alone, so its time for N tokens is
the same span.

The current figures, class by class, are in [measured.md](measured.md).

Energy (B-4 in `docs/release/0.9.4/ai.md`) comes from the CPU package
RAPL counters that `tools/nonos_tide_ladder` reads on a bare-metal host;
decode joules per token is the mean package power of a run over its decode
rate ([`nonos_tide_ladder/energy.py:17`](../../../tools/nonos_tide_ladder/energy.py#L17 "RAPL")). The KVM guest of this page
exposes no readable counter, so it gives no energy figure
([`0.9.4/ai.md:25`](../../release/0.9.4/ai.md#L25 "B-4")).

Bits do not change with speed work: the outputs of every class are held to
scalar by `tide_engine_proofs`, so a faster kernel prints the same tokens
([`tide_engine_proofs/README.md:18`](../../../userland/tide_engine_proofs/README.md#L18 "scalar")).

## Measure on a booted image

`tools/nonos_tide_ladder` boots a NØNOS image with the capsule on each
tier (`abi/engine.toml` `[tiers_v1]`: 4g, 8g, 16g, 32g, 64g,
[`abi/engine.toml:331`](../../../abi/engine.toml#L331 "classes")), runs the
gate sessions and records tokens, receipts, tok/s and memory as gate
rows. Figures on this page are from a Linux host; the release figures
are those of the ladder, listed in `docs/release/0.9.4-tide-ladder.md`.

## Limits

- ARM speeds: NEON, dot and SME run here only under QEMU, which says
  nothing of a real core speed.
