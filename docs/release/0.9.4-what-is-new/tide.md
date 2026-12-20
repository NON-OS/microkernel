# Tide, the inference engine

Tide is the CPU inference engine behind the `engine.tide` service: it reads GGUF models in place, runs one wave of many sessions a layer at a time, and gives the same bits on every CPU class, so a receipt can be checked by running the request again. None of it was in 0.9.3.5; 0.9.4 adds the engine, its capsule, the host bench, the booted ladder against llama.cpp, and the proofs. The agents that use it are on [agents.md](agents.md); the split across two machines is on [memory-and-mesh.md](memory-and-mesh.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    drive[models drive, pinned SHA-256]:::trusted
    fit[fitted file, named by digest]:::trusted
    kern[kernel: heap and DriveModels grant]:::ring0
    cap[capsule_tide engine.tide]:::ring3
    tiers[tiers::choose]:::ring3
    small[TooSmall: nothing loaded]:::refused
    wave[tide::wave, held and streamed units]:::ring3
    k[kernels per CPU class]:::ring3
    eng[Engine: drafts, copy, memo, KV]:::ring3
    rec[receipt and inference record]:::trusted
    jury[replay in a fresh session]:::ring3
    users[agent_forge, tide_serve, tide_wasm]:::ring3
    bench[tide_bench and the ladder]:::ring3
    kern -->|free memory, heap| cap
    cap -->|free MiB| tiers
    tiers -->|under 1,700 MiB| small
    drive -->|1 MiB blocks checked| cap
    fit -->|kept experts| wave
    cap -->|model set| wave
    wave -->|unit i while i+1 reads| k
    k -->|logits| eng
    users -->|requests over the ABI| eng
    eng -->|tokens and receipt| rec
    rec -->|context and output| jury
    bench -->|tok/s beside llama.cpp| eng
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### Model formats and families

- GGUF is parsed from the first bytes of the file, strings and tensors kept as ranges into it, and a malformed header is refused (fuzz target `gguf_header`). [`userland/tide_engine/src/gguf/file.rs:40`](../../../userland/tide_engine/src/gguf/file.rs#L40 "parse")
- Weights in F16, Q8_0, Q4_0, Q5_0, Q5_1, Q2_K to Q6_K and IQ4_NL, each read as llama.cpp reads it. [`userland/tide_engine/src/quant/ty.rs:19`](../../../userland/tide_engine/src/quant/ty.rs#L19 "GgmlType"), [`userland/tide_engine/src/quant/iq4_nl.rs:50`](../../../userland/tide_engine/src/quant/iq4_nl.rs#L50 "dequantize")
- Qwen2, Qwen3, Llama, Qwen3 mixture of experts and DeepSeek-V2/V3, including sigmoid routing and the split latent attention computed absorbed. [`userland/tide_engine/src/model/arch.rs:19`](../../../userland/tide_engine/src/model/arch.rs#L19 "Arch"), [`userland/tide_engine/src/forward/mla_absorb.rs:50`](../../../userland/tide_engine/src/forward/mla_absorb.rs#L50 "project")
- `tide_text` tokenizes and renders chat templates (DeepSeek-V3 and Kimi K2 pre-tokenizers included); text inside a message is encoded with special tokens off, so it cannot forge a template token. [`userland/tide_text/src/chat.rs:89`](../../../userland/tide_text/src/chat.rs#L89 "render_marked"), [`userland/tide_text/src/tokenizer.rs:46`](../../../userland/tide_text/src/tokenizer.rs#L46 "encode_marked")

### Kernels per CPU class

- Nine classes: scalar, AVX2, AVX-512BW, AVX-512 VNNI, AMX, NEON, SDOT, SME and wasm simd128; `best` takes the last class the CPU and its OS run. [`userland/tide_engine/src/kernels/class.rs:58`](../../../userland/tide_engine/src/kernels/class.rs#L58 "BUILT"), [`userland/tide_engine/src/kernels/class.rs:98`](../../../userland/tide_engine/src/kernels/class.rs#L98 "best")
- Every class sums integer products exactly and folds one float term per block in block order, so a SIMD class gives the bits of the scalar one whatever the batch or thread count. [`userland/tide_engine/src/kernels/fold.rs:86`](../../../userland/tide_engine/src/kernels/fold.rs#L86 "q4_k_step")
- Tile kernels pack a wave batch for 16 rows by 16 activations (vpdpbusd, TDPBSSD, SMOPA); decode row kernels prefetch 24 blocks ahead. [`userland/tide_engine/src/kernels/set.rs:104`](../../../userland/tide_engine/src/kernels/set.rs#L104 "batch")

### Waves, memory tiers and fitted models

- A streamed wave reads unit i+1 while unit i computes; `Held` keeps whole units within a budget, and `Recent` keeps routed experts and can read the predicted experts of the next layer ahead (off unless asked). [`userland/tide_engine/src/tide/wave.rs:34`](../../../userland/tide_engine/src/tide/wave.rs#L34 "wave"), [`userland/tide_engine/src/tide/held.rs:26`](../../../userland/tide_engine/src/tide/held.rs#L26 "Held"), [`userland/tide_engine/src/tide/recent.rs:80`](../../../userland/tide_engine/src/tide/recent.rs#L80 "predicting")
- Five machine classes (4g, 8g, 16g, 32g, 64g), each with its floor of free memory, agents, KV budget and held or streamed members; `choose` takes the largest class the free memory reaches and refuses under 1,700 MiB. [`userland/tide_engine/src/tiers/table.rs:60`](../../../userland/tide_engine/src/tiers/table.rs#L60 "CLASSES"), [`userland/tide_engine/src/tiers/choose.rs:66`](../../../userland/tide_engine/src/tiers/choose.rs#L66 "choose")
- A fitted mixture keeps the experts a routing profile used most within a memory budget and gives the tokens of the full model; one fit is pinned (qwen3-30b-a3b at 4096 MiB), and the capsule serves it only to a request that allows it and names its digest. [`userland/tide_engine/src/tide/fitted.rs:44`](../../../userland/tide_engine/src/tide/fitted.rs#L44 "fit"), [`userland/tide_engine/src/fits.rs:44`](../../../userland/tide_engine/src/fits.rs#L44 "FITS"), [`userland/capsule_tide/src/fitted/rule.rs:53`](../../../userland/capsule_tide/src/fitted/rule.rs#L53 "wanted")

### Drafting, copy drafts and memoisation

- A draft model proposes tokens and one wave checks them; a model can draft for itself by skipping layers. Only the number of waves changes, never a token. [`userland/tide_engine/src/engine/draft.rs:35`](../../../userland/tide_engine/src/engine/draft.rs#L35 "attach_draft"), [`userland/tide_engine/src/model/skip.rs:40`](../../../userland/tide_engine/src/model/skip.rs#L40 "skipping")
- Copy drafts: a request names source spans, and where the last three tokens of its context occur in them, up to 32 tokens that follow are proposed and the wave keeps only those it would make itself. [`userland/tide_engine/src/engine/copy.rs:32`](../../../userland/tide_engine/src/engine/copy.rs#L32 "LONGEST"), [`userland/tide_engine/src/engine/copy.rs:66`](../../../userland/tide_engine/src/engine/copy.rs#L66 "follow")
- Exact memoisation: a deterministic request whose receipt inputs, budget and stop tokens equal a finished one is answered from its tokens with no wave, under the same receipt. [`userland/tide_engine/src/engine/memo.rs:76`](../../../userland/tide_engine/src/engine/memo.rs#L76 "key")
- The night drafter: when `engine.tide` is idle the drafter trains on the answers of the target and keeps the new adapter only if it proposes the target token more often on held-out lessons. [`userland/tide_engine/src/adapt/night.rs:65`](../../../userland/tide_engine/src/adapt/night.rs#L65 "night"), [`userland/capsule_tide/src/night.rs:36`](../../../userland/capsule_tide/src/night.rs#L36 "tonight")

### KV cache, receipts and replay

- A session cache holds 16, 8 or 4 bits a value (the 4-bit form keeps keys at Q8_0, values at Q4_0); a session on a shared prefix holds only its own positions, and shared positions are counted once. [`userland/tide_engine/src/kv/format.rs:45`](../../../userland/tide_engine/src/kv/format.rs#L45 "split"), [`userland/tide_engine/src/kv/cache.rs:60`](../../../userland/tide_engine/src/kv/cache.rs#L60 "on"), [`userland/tide_engine/src/kv/head.rs:58`](../../../userland/tide_engine/src/kv/head.rs#L58 "held")
- A session can sleep, its cache put in a vault, and wake where it stopped; its running request waits. [`userland/tide_engine/src/engine/hibernate.rs:38`](../../../userland/tide_engine/src/engine/hibernate.rs#L38 "hibernate")
- An inference record replays in a fresh deterministic session, answering whether the output came again token for token. [`userland/tide_abi/src/replay.rs:26`](../../../userland/tide_abi/src/replay.rs#L26 "ReplayCall")

### The capsule, the clients and the tools

- `capsule_tide` is `engine.tide` on NONOS: it sizes its heap for the machine class from free memory and reads models off the signed models drive, each 1 MiB block checked against its digest before use. [`userland/capsule_tide/src/memory.rs:57`](../../../userland/capsule_tide/src/memory.rs#L57 "init"), [`userland/capsule_tide/src/sizing.rs:30`](../../../userland/capsule_tide/src/sizing.rs#L30 "heap_bytes"), [`userland/capsule_tide/src/direct/checked.rs:89`](../../../userland/capsule_tide/src/direct/checked.rs#L89 "read")
- `tide-serve` answers the llama.cpp server endpoints the agents call, concurrent requests carried in waves; `tide_wasm` runs SmolLM2-135M in a browser tab. [`userland/tide_serve/src/serve.rs:43`](../../../userland/tide_serve/src/serve.rs#L43 "run"), [`userland/tide_wasm/check.sh:23`](../../../userland/tide_wasm/check.sh#L23 "check.sh")
- `tide_bench` runs the engine on a host: `tide-run` (resident or streamed with O_DIRECT), `tide-drive`, `tide-peak`, `tide-kernels`, `tide-roofline`, `tide-fit`, `tide-fork` and others. [`userland/tide_bench/src/bin/tide_run.rs:64`](../../../userland/tide_bench/src/bin/tide_run.rs#L64 "main"), [`userland/tide_bench/src/direct.rs:37`](../../../userland/tide_bench/src/direct.rs#L37 "open")
- `nonos_tide_ladder` boots each class at its memory and runs llama.cpp on the same files, memory cap and threads; it reads RAPL package counters for joules per token and gives no figure where they are absent. [`tools/nonos_tide_ladder/energy.py:58`](../../../tools/nonos_tide_ladder/energy.py#L58 "joules"), [`tools/nonos_tide_ladder/compare.py:38`](../../../tools/nonos_tide_ladder/compare.py#L38 "per_token"), [`tools/nonos_tide_ladder/r8.py:44`](../../../tools/nonos_tide_ladder/r8.py#L44 "versus")

## Measured against llama.cpp

As [ai.md](../0.9.4/ai.md) rows B-1 to B-3 and [measured.md](../../userland/tide/measured.md) state them: an x86-64 KVM guest (Xeon at 2.1 GHz, AVX-512, VNNI and AMX), 4 vCPUs and 4 threads, qwen2.5-coder-1.5b-instruct Q4_K_M, each class against the llama.cpp `00af635` build for its instructions, the mean of three interleaved pairs at 52d4ef64f0 (avx2 and avx512 at 128 tokens at 307c2f5e76, six pairs). A host run, not booted. Tokens per second, Tide / llama.cpp:

| Class | Decode | Prefill 128 | Prefill 512 | Prefill 2048 |
|---|---|---|---|---|
| avx2 | 21.7 / 19.4 (1.12x) | 113.3 / 91.6 (1.24x) | 135.9 / 109.9 (1.24x) | 111.7 / 88.2 (1.27x) |
| avx512 | 23.6 / 18.1 (1.30x) | 132.8 / 123.5 (1.08x) | 141.2 / 120.7 (1.17x) | 130.9 / 119.2 (1.10x) |
| vnni | 25.6 / 18.7 (1.37x) | 199.2 / 142.5 (1.40x) | 194.4 / 141.1 (1.38x) | 166.5 / 129.6 (1.28x) |
| amx | 28.3 / 18.2 (1.55x) | 231.7 / 185.1 (1.25x) | 282.6 / 236.6 (1.19x) | 191.0 / 177.5 (1.08x) |

- Time to first token (B-3): Tide is first on every x86 class at 128, 512 and 2048 tokens; at 2048 tokens on amx, 10.721 s against 11.541 s.
- A mixture larger than memory, as ai.md states it: Qwen3-30B-A3B Q4_K_M (18.6 GB) in the same 15 GiB guest, 4 threads, 64 decoded tokens, Tide streamed with 4096 MiB held and an 8192 MiB predicting expert cache, 3.06 tokens per second; llama.cpp (AMX build, file mapped, weights not repacked) 3.66. Tide is slower here (0.84x).
- Kernel limits (B-5): decode reads Q6_K at 88% to 90% of the 49.6 GB/s stream rate on avx512, vnni and amx; the prefill tile kernels reach 28% to 42% of the multiplier for Q4_K on the vector classes and 8% on amx.
- A DeepSeek-V3 shaped file (Moonlight-16B-A3B Q2_K), host run on 4187eba46: resident decode 2.23 tok/s, streamed with 1 GiB held 1.77 tok/s; the file opens and answers, the speeds are not a record.

## Changed

- `make dev-image` with no `PROFILE` or `BARE` now builds with `--tide` and the City, so the default development image carries `engine.tide`. [`mk/top/dev.mk:12`](../../../mk/top/dev.mk#L12 "DEV_DESKTOP")
- Nothing else here changed behaviour: Tide, its capsule, its tools and `abi/engine.toml` did not exist at 0.9.3.5.

## Status and limits

From [ai.md](../0.9.4/ai.md), [ai-records.md](../0.9.4/ai-records.md) and [0.9.4-gates.md](../0.9.4-gates.md). No row of this area has passed.

- B-1, B-2, B-3: built (x86 ahead in a host KVM guest; Arm not run). Gate T23: built (x86 classes ahead in a host KVM guest; Arm and the M5 not run).
- B-8, B-9, B-11, B-12, B-13, B-15 to B-21: built. B-9 has no speed-up figure on main; B-11 and B-12 have no whole autonomy run and no booted run.
- B-4 (joules per token: the KVM guest has no powercap tree, so a bare-metal host is needed), B-5, B-6, B-7 (not yet measured on a real NVMe drive), B-10, B-14: open.
- B-S3 and B-S4: built. B-S1 (4g) and B-S2 (8g) booted runs: open.
- B-R4: built (no run has reached its gate line; its evidence table is pending). B-R1, B-R2, B-R3, B-R8: open.
- CMP-ENG: built; its gate text records an earlier host run at d6e3b3470e (decode 18.3-19.0 vs 18.6, prefill 107-120 vs 207).
- AMX stays off on a booted NONOS: the XCR0 of the kernel does not enable the tile state. The Arm classes have not run on a real core.

## Check it yourself

```sh
cargo test --release --manifest-path userland/tide_engine_proofs/Cargo.toml
cargo run --release --manifest-path userland/tide_bench/Cargo.toml --bin tide-run -- MODEL 100,200,300,400 129 4 avx2
cargo run --release --manifest-path userland/tide_bench/Cargo.toml --bin tide-drive -- MODEL 8
(cd userland/tide_engine/fuzz && cargo +nightly fuzz run gguf_header corpus/gguf_header)
userland/tide_wasm/check.sh MODEL.gguf
(cd tools && python3 -m unittest nonos_tide_ladder.test_energy nonos_tide_ladder.test_r8)
python3 tools/nonos-tide-ladder.py --image <image> --models <dir> --smp 8 --twice --out target/tide-ladder
```
