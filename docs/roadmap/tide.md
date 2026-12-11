# Tide and the inference engine

Code: `tide_engine`, `tide_abi`, `tide_serve`, `tide_bench`, `tide_text`,
`capsule_tide`, and the NVMe driver.

## The limit

Generating one token for one stream reads every active weight once, so
single-stream speed is memory bandwidth divided by the bytes read per
token. Tide works on all three terms: bytes per token (quantisation,
sparsity, mixture-of-experts), tokens per read (many thoughts per wave,
drafts verified in one pass), and whether the weights are read at all
(memoisation, copying from the project). Every figure below is a target
until its gate has run.

## How Tide works

1. Models are kernel objects. A model file is admitted once, hashed, laid
   out on NVMe in 2 MiB extents in the order a pass reads it, and held
   read-only. Every thought on it shares it.
2. The wave. The kernel NVMe driver reads layer n+1 by DMA into pinned,
   cache-aligned buffers (no file system, no page cache) while every core
   computes layer n for every ready thought. One pass over the weights
   advances every waiting thought by one step. All DMA goes through the
   IOMMU, and an IOVA is returned only after the read that uses it has
   completed and the IOTLB has been invalidated.
3. Resident when it fits. A model that fits in RAM stays there and Tide
   only schedules. Otherwise the hottest layers and experts stay resident
   and the rest stream; the hardware planner chooses the split.
4. Speculative waves. A small drafter (0.6B to 1.7B) proposes k tokens per
   thought and one pass verifies them all. The output is exactly the large
   model.
5. Mixture-of-experts. Only the experts some ready thought routes to are
   read; the router runs one layer ahead.

## Components and gates

| Row | Component | Method | Gate |
|---|---|---|---|
| B2 | NVMe DMA path | kernel driver, pinned buffers, queue depth per drive | 90% of the drive measured read speed |
| B3 | waves with prefetch | double buffering, layer n+1 during n | a model four times RAM runs; tokens per wave measured |
| B4 | speculative waves | drafts per thought, one verification pass | tokens per pass against plain decoding |
| B5 | shared prefix, 4-bit KV | the KV pages of the thought | thoughts per GB |
| B6 | expert reads | router one layer ahead | bytes read per wave |
| B9 | interactive beside agents | reserved slot | chat latency with 32 agents running |
| B10 | kernels per CPU | AVX2, AVX-512, VNNI, AMX-INT8; NEON, SVE2, SME2 | Roofline 80 |
| B11 | deterministic mode | fixed reduction order, slots, seeded sampling | identical tokens on two machines of a class |
| T11 | nightly drafter | fine-tune a 0.6-1.7B drafter each night on the outputs of the large model over the work of the person | acceptance length rises; output unchanged |
| T13 | per-person precision | frequently used experts at higher precision in RAM, the rest at 2 bits on NVMe | RAM share, tokens per second, sealed-test pass rate unchanged |
| T14 | vector quantisation | 2 to 2.5 bits per weight, decoded in the kernels | quality and tokens per second per pack |
| T15 | hardware planner | measure ISA, cores, caches, RAM and NVMe bandwidth, power; choose model, bits, drafter, agent count and split; re-plan on power and heat | within 10% of exhaustive search |
| T16 | Roofline 80 | every kernel at 80% or more of the measured limit on each machine class | per-class table; any kernel under 80% blocks the release |
| T19 | diff output | agents emit edits, not files | tokens per merged change |
| T20 | copy drafts | drafts copied from granted files, 20 to 50 tokens per span | accepted tokens per pass on code |
| T21 | self-drafting | layer skip and multi-token heads, every token verified | passes per token; output unchanged |
| T22 | exact memoisation | identical receipt inputs answered from cache with a receipt of sameness | hit rate; a replay matches |
| T23 | first on every class | head to head against llama.cpp, and MLX on the M5 | any class not first blocks the release |

## The comparison table

For each machine class (4, 8, 16, 32 and 64 GB as KVM guests with memory
caps; an HP laptop with 8 GB on bare metal; a MacBook Air M5 with
24 GB), and for each model (Qwen3 0.6B to 32B, Qwen3-30B-A3B,
DeepSeek-R1-Distill 7B to 70B, and through Tide the 671B and 1T
mixture-of-experts models), Tide reports:

- tokens per second for one stream, and in aggregate for 8, 32 and 64 thoughts;
- time to first token;
- joules per token where the machine reports power.

Each figure is measured against llama.cpp built with its best flags under
Linux on the same machine, with the same file and quantisation. The table is
published per class with commit, command and receipt. The 64 GB class needs
about 81 GB of disk and runs on a rented machine.

## Records

| Row | Floor |
|---|---|
| R1 | a 1T mixture-of-experts model on a 16 GB laptop, 1 token per second |
| R2 | 671B on 16 GB, 2 tokens per second |
| R3 | 405B dense serving 64 agents, 2 tokens per second aggregate |
| R4 | 70B for 32 agents on 16 GB (10 aggregate), 8 agents on 8 GB (4), and on 4 GB at all (1) |
| R5 | fewest joules per token in each class |
| R7 | every record re-checkable byte for byte |
| R8 | a 30B mixture-of-experts model on 8 GB, decoding faster than llama.cpp on the same machine with 32 GB |
| R9 | the largest model per GB of RAM in each class: published as parameters per GB at 1 token per second or more, beside the largest llama.cpp model on the same machine |
| R10 | a model 4 times the size of RAM, cold start to first token in under 10 seconds |

GPU records follow the release.
