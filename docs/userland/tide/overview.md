# Tide overview

This page is for a reader who needs to know what Tide is and where it sits
before reading its design. Tide runs language models on the CPU of the machine for many agents at once: it reads GGUF model files in place, advances
every waiting session by one shared read of the weights (a **wave**), and
gives each finished request a receipt that names the model, the input and
the CPU class that made its tokens.

## Where it sits

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    agent[Agent process] -->|engine ABI frames on port 4620| capsule[capsule_tide: engine.tide]
    capsule -->|frames| service[tide_engine::service]
    service -->|requests, waves| engine[tide_engine::engine]
    engine -->|forward pass| kernels[kernels per CPU class]
    engine -->|units of weights| tide[tide::wave]
    tide -->|reads| store[Model file on the volume]
    capsule -->|matmul chunks| crew[Worker threads]
```

- **`userland/tide_abi`** pins the bytes of every call (`abi/engine.toml`,
  version 1) and is the only crate a caller needs.
- **`userland/tide_engine`** is the engine: `no_std` with `alloc`, no
  threads of its own. Whoever runs it hands it a `Pool` of workers and a
  `Store` that gives model bytes.
- **`userland/capsule_tide`** is the engine as a NØNOS capsule. It answers
  frames on `engine.tide` (port 4620, replies on 4621), runs a wave while
  any session has work, and starts one worker thread per processor beyond
  the first, at most 15. The crew times its rounds by the time-stamp
  counter and holds the width that runs fastest on the machine, searched
  for again now and then; on a guest whose processors are threads of the
  host, fewer workers can finish a round sooner
  (`userland/tide_engine/src/pool/tune.rs`). The width never changes a
  result.
- **`userland/tide_bench`** runs the same engine on a Linux host with
  `std` threads, for measurement against llama.cpp.
- **`userland/tide_engine_proofs`** holds the tests of the engine: every
  kernel class against scalar, batches against single rows, streamed waves
  against resident ones, receipts across runs.

## What a model can be

| Property | What Tide does |
|---|---|
| Weight formats | f16, Q8_0, Q4_0, Q5_0, Q5_1, Q2_K, Q3_K, Q4_K, Q5_K, Q6_K, IQ4_NL, read as llama.cpp reads them (`tide_engine_proofs/golden/`) |
| Architectures | Qwen2, Qwen3, Llama (with `rope_freqs`), Qwen3 MoE, DeepSeek-V2 (latent attention, YaRN); DeepSeek-V3 expert routing (sigmoid scores, selection bias, expert groups), low-rank query, and the latent expansion whole, or split (`attn_k_b`, `attn_v_b`) and then computed absorbed, the cache holding one latent per position |
| Size | Held in memory when it fits; otherwise streamed a layer at a time from the drive (`tide::wave`), holding two units |
| Split files | gguf-split parts read as one span |
| Which files | Only models whose SHA-256 the signed catalogue pins (`tide_engine::catalogue`, `userland/tide_engine/MODELS.md`) |

## What a session gets

- A KV cache at 16, 8 or 4 bits a value, alone or on a shared prefix
  that is held once for every session opened on it.
- Sampling as the ABI specifies: greedy, or seeded with temperature,
  top-k and top-p, where each draw depends only on the seed and the
  position.
- A deterministic mode whose tokens depend only on the model, the input,
  the seed and the settings, and a receipt and inference record that a
  second machine re-runs to check them (`tide-replay`).
- Hibernation: an idle session cache moves to the volume with its
  SHA-256 and comes back byte for byte.
- Speculative waves with a draft model, which change the number of waves
  and never the tokens.

## Why waves

A decoding step reads every weight once. On a CPU that read, not the
arithmetic, sets the speed, so Tide makes one read serve every session
that has work: each layer is applied to every waiting row before the next
layer is needed. Qwen3-32B Q4_K_M streamed on a 15 GiB host reads
18424 MiB per wave whether 1 or 32 sessions ride it, and holds 650 MiB
for one session and 1199 MiB for 32 (`tide-wave`, gate M3 in
`userland/tide_engine/README.md`).

## Limits

- The speeds in [measured.md](measured.md) are those of a Linux host; a booted
  NØNOS image are the Tide ladder
  (`docs/release/0.9.4-tide-ladder.md`).
- Receipts agree across classes and processes on one host and under QEMU
  on aarch64; two physical machines of one class are not part of that
  evidence.
