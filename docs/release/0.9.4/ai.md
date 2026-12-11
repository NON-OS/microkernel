# 0.9.4 rows: the AI computer

Roadmap: [tide.md](../../roadmap/tide.md),
[thought.md](../../roadmap/thought.md), [agents.md](../../roadmap/agents.md),
[memory.md](../../roadmap/memory.md), [mesh.md](../../roadmap/mesh.md).

## The engine

CPU only, against llama.cpp (and MLX on the M5) on the same machine, same
model file and quantisation. Last host measurement, Qwen3-30B-A3B in 15 GB,
4 threads, streamed: decode 4.89-4.93 against 6.29 tokens per second.

| Row | Gate | Area | Status |
|---|---|---|---|
| B-1 | decode tokens per second at or above llama.cpp on every machine class (existing T23). Measured on an x86-64 KVM guest (Xeon @ 2.10GHz with AMX), 4 threads, qwen2.5-coder-1.5b-instruct Q4_K_M, tg128, interleaved with llama.cpp 00af63567 built three ways: no-AMX (GGML_NATIVE=OFF, AVX-512 with VNNI, BF16 and VBMI), native with AMX, and AVX2 alone (GGML_NATIVE=OFF, AVX, AVX2, FMA and F16C on, every AVX-512, VNNI and AMX option off). With 64-row decoding tasks: class vnni 24.82 against 22.31 for the no-AMX build (1.11x); amx 26.10 against 17.77 for the AMX build (1.47x); avx2 23.18 against 21.95 for the AVX2 build (1.06x); avx512 23.03 against 21.09 for the no-AMX build before them (1.09x). Open: the Arm classes (on the M5 the sme class decodes one sequence on the dot kernels: its tiles take sixteen activations or more, four for Q8_0, which the one token of a decoding step is not; the run is [docs/apple/m5-decode.md](../../apple/m5-decode.md)), Zen 4 | engine | failing |
| B-2 | prefill tokens per second at or above llama.cpp on every class. Measured on an AMD Ryzen 9 7900, 4 pinned idle physical cores, qwen2.5-coder-1.5b-instruct Q4_K_M (sha256 cc324af0…bb046), tide_bench against llama-bench at llama.cpp 00af635, 10 interleaved repetitions each: pp128 94.2 against 255.8 tokens per second (0.37×), pp512 86.2 against 223.0 (0.39×). Rerun (VNNI batch kernels, table-built Q4_K split runs, VNNI Q6_K tiles, sub-block Q4_K sums, fold quads packed once per batch), same model, cores, tools and 10 interleaved repetitions, on a loaded host (load average 16-17 from other work on every core): pp128 152.7 against 189.9 tokens per second (0.80×), pp512 148.7 against 188.7 (0.79×). NØNOS rose from 94.2 and 86.2 under heavier load; llama.cpp fell from its idle 255.8 and 223.0, so the ratio is for a loaded host and an idle-host rerun is to come. Rerun (adds cache-blocked attention and VNNI Q6_K sub-block sums), kernel class X86Vnni with 4 threads on every run, the benchmark cores free of other fuzzing but not idle (load average 16-19 from other users): pp128 189.1 against 194.9 (0.97×), pp512 171.9 against 205.9 (0.83×), pp2048 126.8 against 184.8 (0.69×); long prompts are the remaining gap. On an x86-64 KVM guest (Xeon @ 2.10GHz with AVX-512 VNNI), class vnni, 4 threads, interleaved with llama.cpp 00af63567 built without AMX (GGML_NATIVE=OFF, AVX-512 with VNNI, BF16 and VBMI), at the commit that stores tile columns with a plain loop: pp2048 129.3 against 127.7 tok/s over six pairs (1.01x), pp512 154.7 against 134.6 over three (1.15x). On the same guest, class avx2 against llama.cpp built for AVX2 alone (AVX-512, VNNI and AMX off), with Q6_K in the AVX2 tile pass: pp512 102.7 against 101.3 tok/s over three pairs (1.01x) and 84.5 against 79.9 over three more (1.06x), pp2048 78.5 against 85.8 over two (0.91x), with paired queries in its attention 80.0 against 86.6 over three (0.92x), with its tiles stored activation-major pp2048 81.4 against 85.2 (0.96x) and pp512 97.8 against 90.6 (1.08x), and with each packed group held in L2 across a task Q4_K rows pp2048 89.4 against 84.3 (1.06x), three pairs each. Class amx against the native build of llama.cpp with AMX, with the bounds of the attention checked once a call: pp2048 172.5 against 188.2 over three pairs (0.92x). With fused multiply-adds in attention and its weighing on 512-bit registers: 187.0 against 196.8 (0.95x). Open: pp128, pp2048 on the AMX class against their llama builds, the Arm classes (on the M5 the sme class tiles the prompt through the outer products of the streaming unit, against llama.cpp CPU and Metal builds: [docs/apple/m5-decode.md](../../apple/m5-decode.md)), Zen 4 | engine | failing |
| B-3 | time to first token at or below llama.cpp. Method: one session, the model loaded, the time from the submission of a prompt to its first greedy token: `tide-run` prefill time (the forward pass of the prompt, the last row logits and the sample) against `llama-bench -p N -n 0` (whose prompt pass computes the last row logits alone), three interleaved pairs at each length, 4 threads, the x86-64 KVM guest (Xeon @ 2.10GHz), each class against the llama.cpp 00af635 build for it (AVX2 alone; AVX-512 with VNNI, no AMX; native with AMX). At 15dcc97671, seconds, Tide against llama.cpp: avx2 N=128 1.364 against 1.339 (0.98x), 512 4.987 against 5.446 (1.09x), 2048 20.94 against 24.44 (1.17x); vnni 128 0.885 against 1.038 (1.17x), 512 3.414 against 3.790 (1.11x), 2048 14.31 against 15.59 (1.09x); amx 128 0.595 against 0.603 (1.01x), 512 2.231 against 2.176 (0.98x), 2048 10.93 against 11.04 (1.01x). Open: AVX2 at 128 and AMX at 512, within noise of llama.cpp; the Arm classes | engine | failing |
| B-4 | joules per token at or below llama.cpp (R5) | engine | open |
| B-5 | every kernel at 80% of the measured limit: AVX2, AVX-512, VNNI, AMX (existing T16) | engine | open |
| B-6 | the same on NEON, SVE2 and SME2 | engine | open |
| B-7 | weights streamed from NVMe at 90% of the drive rated read | engine | open |
| B-8 | layer n+1 read while layer n computes; experts read only when routed and predicted ahead | engine | built |
| B-9 | speculative waves; self-drafting (1.93x on a small model) on every class | engine | open |
| B-10 | the nightly drafter, trained on verified work, signed as a model object (T11) | engine | open |
| B-11 | copy drafts from the project (T20) | engine | open |
| B-12 | exact memoisation with sameness receipts (T22) | engine | open |
| B-13 | deterministic mode: identical tokens on two machines of a class | engine | open |
| B-14 | the Hardware Oracle within 10% of exhaustive search (T15) | engine | open |
| B-15 | the GGUF header, its metadata and its tensor table fuzzed (`gguf_header`): a malformed header is refused, never a panic | engine | built |
| B-16 | Q4_K blocks fuzzed against ggml decode and the scalar class on every class the CPU runs, tiles included (`q4k_block`) | engine | built |
| B-17 | a models drive read by its pins fuzzed with a bit flipped anywhere: refused, or the bytes of the file (`pkg_models`) | engine | built |
| B-18 | the tile kernels read only inside the packed batch: a batch whose activations are not the rows' length is not tiled | engine | built |
| B-19 | every unsafe block and unsafe fn in the tide crates names its invariant, checked by `tide_unsafe` | engine | built |
| B-20 | no hand-written tide source file over 125 lines; a generated Unicode table may be longer | engine | built |
| B-21 | the tile path fuzzed with any kind, row and activation length, its inputs ending at a guard page (`tile_rows`): no read past them | engine | built |

## The records

Each published beside llama.cpp on the same machine, with a recorded run and
a receipt re-checkable byte for byte (R7). Rows R1-R10 are in
[tide.md](../../roadmap/tide.md); renting a machine for one is approved
before it runs.

| Row | Gate | Area | Status |
|---|---|---|---|
| B-R4 | R4: 70B for 32 agents on 16 GB (10 tokens per second aggregate), 8 agents on 8 GB | engine | built (run in progress) |
| B-R2 | R2: DeepSeek 671B on 16 GB, 2 tokens per second | engine | open |
| B-R1 | R1: a 1T mixture-of-experts model on 16 GB, 1 token per second | engine | open |
| B-R3 | R3: 405B dense serving 64 agents | engine | open |
| B-R8 | R8: a 30B MoE on 8 GB faster than llama.cpp with 32 GB | engine | open |

The evidence of B-R4, run 009, both sides in a 16 GB KVM guest with the model
read past the page cache of the host (`cache=none`, O_DIRECT):

| Field | Value |
|---|---|
| Commit | pending 009 (on or after a later change) |
| Image sha256 | pending 009 |
| Machine | pending 009 (CPU model, cores, RAM, drive) |
| NONOS command | `python3 tools/nonos-tide-ladder.py --image <image> --models <dir> --smp 8 --r4 --out target/tide-ladder-r4` |
| NONOS result | pending 009: r4.md 32-agent tokens/s together, the single session tok/s, `[TIDE-R4]` read rate, the heap line |
| llama.cpp command | `nix build .#llama-guest -o target/llama-guest && python3 tools/nonos-llama-guest.py --guest target/llama-guest --models <dir> --smp 8 --reps 1 --out target/tide-ladder-r4` |
| llama.cpp result | pending 009: r4-llama-guest.md pp512, tg128, and -npl 1,32 |
| Logs | pending 009: `16g-r4/serial.log`, `16g-r4/llama-guest.log` |
| Receipt | pending 009 |

## The thought

| Row | Gate | Area | Status |
|---|---|---|---|
| TH-1 | fork under 50 µs with zero copied bytes | kernel | open |
| TH-2 | 1,000 agents sharing one project prefix | kernel | open |
| TH-3 | sleep and wake across a reboot with the same next token | kernel | open |
| TH-4 | a thought moved between two machines mid-task | engine | open |
| TH-5 | every refusal recorded with its reason | kernel | open |
| TH-6 | Lean proof of fork isolation over the code that runs | kernel | open |

## Agents

| Row | Gate | Area | Status |
|---|---|---|---|
| C-1 | the planner writes spec and tests; the user approves once; the tests are sealed (C4) | engine | built |
| C-2 | one box per agent with its worktree alone (C5) | engine | built |
| C-3 | diffs, review and merge only on green | engine | built |
| C-4 | recovery from the flight recorder (C6, I5) | engine | open |
| C-5 | C1 recorded on a booted image | engine | open |
| C-6 | the 50-prompt benchmark on each class, published (C2) | engine | open |
| C-7 | five times the finished tasks per hour of the best agent stacks (C3, CMP-AGT) | engine | open |
| C-8 | persistent agents across reboots | engine | open |
| C-9 | the autonomy rate rises week over week (I4) | engine | open |
| C-10 | the morning report: every claim with a receipt (I6) | engine | open |

## Memory

| Row | Gate | Area | Status |
|---|---|---|---|
| M-1 | everything the user does remembered, encrypted per record | engine | open |
| M-2 | recall filtered by the kernel grants before ranking | kernel | open |
| M-3 | the filter proved in Lean over the code that runs | kernel | open |
| M-4 | forgetting erases the key of the record; the record no longer decrypts | engine | open |
| M-5 | amnesic mode: nothing persists after a session | engine | open |
| M-6 | an injected instruction in recalled text cannot widen a grant: attack suite row | kernel | open |

## The Mesh

| Row | Gate | Area | Status |
|---|---|---|---|
| MS-1 | two machines paired by a console code, local link only | engine | open |
| MS-2 | a model split by layers by measured speed across the pair | engine | open |
| MS-3 | a thought moved mid-task to the other machine | engine | open |
| MS-4 | backups to each other, restored | platform | open |
| MS-5 | a capture shows no Mesh traffic leaving the local link | release | open |
