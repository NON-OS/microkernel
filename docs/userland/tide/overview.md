# Tide overview

This page is for a reader who needs to know what Tide is and where it sits
before reading its design. Tide runs language models on the CPU of the machine for many agents at once: it reads GGUF model files in place, advances
every waiting session by one shared read of the weights (a **wave**), and
gives each finished request a receipt that names the model, the input and
the CPU class that made its tokens ([`src/receipt.rs:26`](../../../userland/tide_abi/src/receipt.rs#L26 "Receipt")).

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
  version 1) and is the only crate a caller needs
  ([`abi/engine.toml:8`](../../../abi/engine.toml#L8 "version")).
- **`userland/tide_engine`** is the engine: `no_std` with `alloc`, no
  threads of its own. Whoever runs it hands it a `Pool` of workers and a
  `Store` that gives model bytes ([`pool/chunks.rs:19`](../../../userland/tide_engine/src/pool/chunks.rs#L19 "Pool"),
  [`model/store.rs:22`](../../../userland/tide_engine/src/model/store.rs#L22 "Store")).
- **`userland/capsule_tide`** is the engine as a NØNOS capsule. It answers
  frames on `engine.tide` (port 4620, replies on 4621), runs a wave while
  any session has work, and starts one worker thread per processor beyond
  the first, at most 15 ([`src/server.rs:28`](../../../userland/capsule_tide/src/server.rs#L28 "SERVICE_PORT"),
  [`capsule_tide/Capsule.mk:9`](../../../userland/capsule_tide/Capsule.mk#L9 "CAPSULE_REPLY_ENDPOINT"),
  [`src/workers.rs:34`](../../../userland/capsule_tide/src/workers.rs#L34 "MOST")). The crew times its rounds by the time-stamp
  counter and holds the width that runs fastest on the machine, searched
  for again now and then; on a guest whose processors are threads of the
  host, fewer workers can finish a round sooner
  ([`src/workers.rs:58`](../../../userland/capsule_tide/src/workers.rs#L58 "_rdtsc"),
  [`pool/tune.rs:26`](../../../userland/tide_engine/src/pool/tune.rs#L26 "SEARCH")). The width never changes a
  result ([`pool/tune.rs:22`](../../../userland/tide_engine/src/pool/tune.rs#L22 "width")).
- **`userland/tide_bench`** runs the same engine on a Linux host with
  `std` threads, for measurement against llama.cpp
  ([`tide_bench/Cargo.toml:36`](../../../userland/tide_bench/Cargo.toml#L36 "tide-run")).
- **`userland/tide_engine_proofs`** holds the tests of the engine: every
  kernel class against scalar, batches against single rows, streamed waves
  against resident ones, receipts across runs
  ([`tide_engine_proofs/README.md:18`](../../../userland/tide_engine_proofs/README.md#L18 "scalar")).

## What a model can be

| Property | What Tide does |
|---|---|
| Weight formats | f16, Q8_0, Q4_0, Q5_0, Q5_1, Q2_K, Q3_K, Q4_K, Q5_K, Q6_K, IQ4_NL, read as llama.cpp reads them ([`golden/make_quants.py:37`](../../../userland/tide_engine_proofs/golden/make_quants.py#L37 "main"), [`quant/iq4_nl.rs:33`](../../../userland/tide_engine/src/quant/iq4_nl.rs#L33 "unpack")) |
| Architectures | Qwen2, Qwen3, Llama (with `rope_freqs`), Qwen3 MoE, DeepSeek-V2 (latent attention, YaRN); DeepSeek-V3 expert routing (sigmoid scores, selection bias, expert groups), low-rank query, and the latent expansion whole, or split (`attn_k_b`, `attn_v_b`) and then computed absorbed, the cache holding one latent per position ([`model/config_read.rs:49`](../../../userland/tide_engine/src/model/config_read.rs#L49 "deepseek2"), [`model/layer_read.rs:88`](../../../userland/tide_engine/src/model/layer_read.rs#L88 "rope_freqs"), [`model/experts_read.rs:50`](../../../userland/tide_engine/src/model/experts_read.rs#L50 "expert_group_count"), [`model/config.rs:52`](../../../userland/tide_engine/src/model/config.rs#L52 "attn_k_b")) |
| Size | Held in memory when it fits; otherwise streamed a layer at a time from the drive (`tide::wave`), holding two units ([`tide/mod.rs:18`](../../../userland/tide_engine/src/tide/mod.rs#L18 "units")) |
| Split files | gguf-split parts read as one span ([`gguf/mod.rs:25`](../../../userland/tide_engine/src/gguf/mod.rs#L25 "split")) |
| Which files | Only models whose SHA-256 the signed catalogue pins ([`src/catalogue.rs:20`](../../../userland/tide_engine/src/catalogue.rs#L20 "Entry"), [MODELS.md](../../../userland/tide_engine/MODELS.md)) |

## What a session gets

- A KV cache at 16, 8 or 4 bits a value, alone or on a shared prefix
  that is held once for every session opened on it
  ([`src/enums.rs:68`](../../../userland/tide_abi/src/enums.rs#L68 "KvBits"), [`kv/cache.rs:17`](../../../userland/tide_engine/src/kv/cache.rs#L17 "prefix")).
- Sampling as the ABI specifies: greedy, or seeded with temperature,
  top-k and top-p, where each draw depends only on the seed and the
  position ([`sample/sampler.rs:27`](../../../userland/tide_engine/src/sample/sampler.rs#L27 "seed")).
- A deterministic mode whose tokens depend only on the model, the input,
  the seed and the settings, and a receipt and inference record that a
  second machine re-runs to check them
  ([`tide_bench/Cargo.toml:92`](../../../userland/tide_bench/Cargo.toml#L92 "tide-replay")).
- Hibernation: an idle session cache moves to the volume with its
  SHA-256 and comes back byte for byte
  ([`engine/hibernate.rs:38`](../../../userland/tide_engine/src/engine/hibernate.rs#L38 "hibernate"),
  [`kv/image.rs:52`](../../../userland/tide_engine/src/kv/image.rs#L52 "digest")).
- Speculative waves with a draft model, which change the number of waves
  and never the tokens ([`engine/draft.rs:20`](../../../userland/tide_engine/src/engine/draft.rs#L20 "speculation")).

## Why waves

A decoding step reads every weight once. On a CPU that read, not the
arithmetic, sets the speed, so Tide makes one read serve every session
that has work: each layer is applied to every waiting row before the next
layer is needed. Qwen3-32B Q4_K_M streamed on a 15 GiB host reads
18424 MiB per wave whether 1 or 32 sessions ride it
([`docs/waves.md:23`](../../../userland/tide_engine/docs/waves.md#L23 "18424")), and peaks at 948 MiB of
memory for one session and 1489 MiB for 32
([`docs/waves.md:30`](../../../userland/tide_engine/docs/waves.md#L30 "1489"), `tide-wave`, gate M3).

## Limits

- The speeds in [measured.md](measured.md) are those of a Linux host
  ([`tide_engine/README.md:13`](../../../userland/tide_engine/README.md#L13 "Linux")); those of a booted NØNOS image
  are in the Tide ladder
  ([0.9.4-tide-ladder.md](../../release/0.9.4-tide-ladder.md)).
- Receipts agree across classes and processes on one host and under QEMU
  on aarch64 ([`tide_engine_proofs/README.md:32`](../../../userland/tide_engine_proofs/README.md#L32 "QEMU")); two physical
  machines of one class are not part of that evidence.
