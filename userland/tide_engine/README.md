# tide_engine

Tide is the engine behind `engine.tide` (`abi/engine.toml`,
`docs/abi/engine.md`): local inference for many patient agents rather than
one impatient person. It reads GGUF models in place, runs the transformer a
layer at a time over a batch of rows from many sessions, keeps each
session KV cache, and samples exactly as the ABI specifies.

It is `no_std` with `alloc` and owns no threads: the caller hands it a
`Pool`. A capsule and `tide_bench` on a host run the same code.

The figures in this file come from the bench programs (`tide_bench`) on
a Linux host, a 4-vCPU Xeon at 2.1 GHz, or from QEMU user mode where it
says so, not from a booted NØNOS image, and none is a release figure.
They are what does not depend on speed: tokens against llama.cpp,
digests, receipts, refusals, memory and sizes. Speeds on each class
against llama.cpp are in
[docs/userland/tide/measured.md](../../docs/userland/tide/measured.md);
the booted image are those of the Tide ladder.

## Layout

| Module | What it holds |
|---|---|
| `gguf` | The header parsed from the first bytes of the file; strings, arrays and tensors stay ranges into it |
| `quant` | f16, Q8_0, Q4_0, Q5_0, Q5_1, Q4_K, Q5_K, Q6_K weights (the formats stock K_M and K_S files mix) and Q2_K and Q3_K (the low-bit mixes of the largest models), each read as llama.cpp reads it (tide_engine_proofs `golden/`); Q8_0 and Q8_K activations; one dot product per row |
| `model` | the shape of the model, every layer tensors and the file span a layer covers, and where bytes live (`Store`) |
| `forward` | RMS norm, RoPE, batched matmul, causal attention, a layer, logits |
| `kv` | A session KV cache at 16, 8 or 4 bits a value, alone or on a shared prefix; truncation for refused drafts |
| `sample` | Greedy and seeded sampling, SplitMix64 draws by position |
| `kernels` | The hot loops once per CPU class: scalar, AVX2, AVX-512BW, AVX-512 VNNI; CPUID detection |
| `engine` | the semantics of the ABI: sessions, requests, waves, drafts, shared prefixes, receipts, status |
| `tide` | Streamed waves: the plan of units, the reader interface, the wave that reads unit i+1 while unit i computes |
| `pool` | The worker interface, the serial pool, and the crew the capsule and the bench run |

## Parts

- [Batch independence, and gate M1: the core against llama.cpp](docs/core.md)
- [Gate M2: kernels per CPU class](docs/kernels.md)
- [Gate M3: a model larger than memory, and the engine](docs/waves.md)
- [Gates M4 and M5: speculative waves, shared prefixes and 4-bit caches](docs/speculation.md)
- [Gate M11: deterministic receipts](docs/receipts.md)
- [Gates M8 and M9: agents as processes, and a chat beside them](docs/agents.md)
- [Gates M6 and M7: mixtures of experts and fitted models](docs/experts.md)
