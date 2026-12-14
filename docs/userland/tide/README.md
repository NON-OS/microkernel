# Tide

Tide is the inference engine of NØNOS: the `engine.tide` service that agents ask for tokens. It
runs GGUF language models on the CPU, larger than memory when it must, and advances every
waiting session on one shared read of the weights, a **wave**. Every CPU class gives the same
bits for the same request, so each answer carries a receipt that a second machine can check by
running the request again. These pages are for someone building on Tide or changing it.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    agents["agents, the forge, tide-serve"]:::ring3 -->|"engine ABI frames"| cap["capsule_tide<br/>engine.tide"]:::ring3
    cap -->|"requests"| eng["tide_engine<br/>sessions, drafts, memo, KV"]:::ring3
    eng -->|"one layer for every waiting row"| wave["tide::wave<br/>held or streamed units"]:::ring3
    wave -->|"pinned SHA-256"| drive["model file on the volume"]:::trusted
    eng -->|"rows"| kern["kernels per CPU class<br/>AVX2 · AVX-512 · VNNI · AMX · NEON · SME"]:::ring3
    eng -->|"tokens and receipt"| rec["receipt_v1<br/>replayable record"]:::trusted
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
```

## At a glance

| | |
|---|---|
| Model files | GGUF, f16 and the Q2_K to Q8_0 and IQ4_NL formats, read as llama.cpp reads them; only models whose SHA-256 the signed catalogue pins ([overview](overview.md)) |
| Architectures | Qwen2, Qwen3, Llama, Qwen3 mixture of experts, DeepSeek-V2 and V3 with latent attention ([overview](overview.md)) |
| Larger than memory | Streamed a layer at a time from the drive, the next layer read while one computes; experts read only when routed ([design](design.md)) |
| Many agents | Qwen3-32B Q4_K_M streamed on a 15 GiB host reads 18,424 MiB per wave whether 1 or 32 sessions ride it ([overview](overview.md)) |
| Same bits everywhere | Integer products summed exactly and one float term folded per block, so batch, thread count and CPU class change nothing ([design](design.md)) |
| Receipts | A 320-byte `receipt_v1` per finished request, and a record a second machine re-runs with `tide-replay` ([records](records.md)) |

## Measured against llama.cpp

Decode speed of Tide where llama.cpp is 1.0, same machine, model file, quantisation and thread
count: an x86-64 KVM guest, Qwen2.5-Coder 1.5B Q4_K_M held in memory, 4 threads, three
interleaved pairs each ([measured.md](measured.md)).

```mermaid
%%{init: {'theme':'neutral', 'themeVariables': {'xyChart': {'plotColorPalette': '#555555'}}}}%%
xychart-beta
    title "Tide decode speed, llama.cpp = 1.0"
    x-axis ["AVX2", "AVX-512", "AVX-512 VNNI", "AMX"]
    y-axis "times llama.cpp" 0 --> 1.6
    bar [1.12, 1.30, 1.37, 1.55]
```

Prefill runs at 1.08x to 1.40x across the same classes and prompts of 128, 512 and 2,048 tokens,
and the time to the first token is at or below llama.cpp on every x86 class (rows B-1 to B-3 of
[the AI rows](../../release/0.9.4/ai.md)). A mixture larger than memory, Qwen3-30B-A3B Q4_K_M
(18.6 GB) streamed on a 15 GiB guest, decodes at 3.06 tokens per second against 3.66 for
llama.cpp (0.84x).

## The pages

| Page | What it answers |
|---|---|
| [overview.md](overview.md) | What Tide is, where it runs, and which crates make it |
| [design.md](design.md) | How a wave runs a model, and why results do not depend on the batch, the thread count or the CPU class |
| [measured.md](measured.md) | Decode, prefill and first-token figures on each CPU class against llama.cpp, with the commands |
| [interfaces.md](interfaces.md) | What Tide offers callers and what it needs from its host |
| [records.md](records.md) | What a receipt and an inference record bind, and how a second machine re-runs a record |
| [operations.md](operations.md) | How to build, test, run and measure it |
| [mesh.md](mesh.md) | How two machines pair by a console code on the local link and move a thought between them |

The engine ABI, frame by frame, is [docs/abi/engine.md](../../abi/engine.md). The evidence for
each gate is in [userland/tide_engine/README.md](../../../userland/tide_engine/README.md); what
0.9.4 adds to Tide is in [What is new: Tide](../../release/0.9.4-what-is-new/tide.md).

## Limits

- The figures above are host runs of `tide_bench` in one KVM guest, not a booted NØNOS image;
  the booted ladder is [0.9.4-tide-ladder.md](../../release/0.9.4-tide-ladder.md).
- The Arm classes (NEON, SME) have no measured figure on a real core yet (B-1 to B-3, B-6).
- Joules per token need a bare-metal host with readable RAPL counters (B-4, open).
- Receipts agree across classes and processes on one host and under QEMU on aarch64; two
  physical machines of one class are not part of that evidence (B-13).
