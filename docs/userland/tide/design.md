# Tide design

This page is for someone changing the engine. It describes how one wave
runs a model and how each step keeps its result the same whatever shares
the wave, however many threads run it and whichever CPU class computes
it. The code is in `userland/tide_engine/src`.

## A wave

`engine::Engine::step` gathers every session with work into one batch of
rows (wave and interactive sessions, background ones while slots are
free, in session order) and hands it to the model `Runner`. The runner
applies each layer to every row before the next layer is needed, then
the output matrix, and the engine samples the logits of each row.

```mermaid
sequenceDiagram
    participant E as Engine::step
    participant R as Runner
    participant T as tide::wave
    participant K as kernels
    E->>R: rows, tokens, caches
    loop each unit (a layer, then output chunks)
        R->>T: unit i
        T-->>T: start reading unit i+1
        T->>K: matmul of unit i over every row
        K-->>T: outputs
    end
    R-->>E: logits of the rows asked for
    E->>E: sample each row at its position
```

- **`Resident`** holds the whole model in memory (`Store`).
- **`Streamed`** reads the model a unit at a time: each layer, then the
  output matrix in row chunks no larger than a layer. `tide::wave` starts
  the read of unit i+1 while unit i computes, and holds at most two
  units. A mixture-of-experts layer reads its router first and then only
  the experts some row chose (`tide::moe_layer`). Experts come from
  memory instead of the drive in two cases:
  - a fitted model keeps a fixed set (`ExpertCache`);
  - `Recent` keeps routed experts across waves within a byte budget,
    dropping the least recently used first and counting hits and misses.
    With `Recent`, each expert is read in spans of its own so it is kept
    whole. `tide-run ... streamed cache=<MiB>` reports its hits.

  `Held` holds whole units in memory within a byte budget, read once. A
  wave neither reads a held unit nor gives its buffers back. A mixture of
  experts' layer units leave out the routed experts, so holding every
  unit keeps attention, norms, routers, shared experts and the output
  matrix while only routed experts stream. `tide-run ... streamed
  held=<MiB> cache=<MiB>` sets both budgets.

  A `Recent` made `predicting` reads experts ahead. When the next layer
  is a held mixture-of-experts layer, the current layer runs that layer
  router on its own post-attention hidden state, and starts reads for the
  predicted experts behind its own. The next layer takes them once its
  attention has run, so their reads overlap it, and keeps them. Prediction
  is off unless asked for (`predict` on `tide-run`). It is right about
  nine times in ten on Qwen3-30B-A3B, but so far its wrong guesses cost
  more than the overlap saves, at one read in flight or several.

  On the host, `tide_bench` reader keeps up to `depth` reads in flight
  (`depth=<n>` on `tide-run`) and hands them back in the order they were
  started.
- **`Held`** and **`Riding`** are the owning forms the capsule uses, on
  the same forward pass.

## A matmul

`forward::matmul` multiplies one weight tensor by every row of the wave.
The rows are quantized once (Q8_0 or Q8_K, `quant::act`), each worker
takes 16 weight rows at a time, and each weight row meets every
activation. On a class with a tile unit and enough rows
(`kernels::tile_from`), the batch is packed once and the tile kernels
form 16 rows by 16 activations per product. When the packed batch is
the L2 of more than half a core (`kernels::l2_bytes`: The cache leaves of CPUID,
or the size the host declares), a worker takes four tiles, and each
pair of activation groups meets all four from cache (the VNNI K-quants
and AMX Q4_K; the other tile kernels take the tiles one at a time). Where the class
writes the kind so (`Kernels::rows_by_act`: the K-quants on VNNI and
AMX), tiles are stored straight into the row of each activation, each
the lines of tile prefetched for writing before its products; otherwise the
outputs are formed weight row by weight row and transposed after. The
quantization, the transpose and the SwiGLU gate are split over the
pool by output too; a single decoding row stays on the calling thread.

## Why results do not depend on the batch

Every output element is computed whole by one worker, from the same
inputs, in the same order. A quantized dot product sums its integer
products exactly and adds one float term per block, in block order, with
the steps in `kernels::fold`, which every class expands from one
definition. A SIMD kernel that forms the integer sums exactly therefore
gives the bits of the scalar kernel. The f32 dot product of the attention has one
fixed order too (`forward::dot8`: eight running sums, multiply then add,
never fused, added pairwise). The exponential of the softmax is tide
(`kernels::exp`): one range reduction and one polynomial, written the same
way in the scalar code and in every class, within 2 units in the last
place of the expf of libm over the scores' range.

`tide_engine_proofs` shows it: a row beside the row of another session, or
computed by 1, 2, 3 or 8 threads, has the bits of the row alone; a prompt
run as one batch equals the prompt run a token at a time; and every class
this CPU has equals scalar on rows with every kind of tail.

## Kernel classes

| Class | ISA | Rows one at a time | the batch of a wave |
|---|---|---|---|
| `Scalar` | any | portable Rust | row by row |
| `X86V3` | AVX2, F16C | 256-bit byte products | AVX2 batch, blocks unpacked once |
| `X86Avx512` | AVX-512BW | 512-bit steps | AVX2 batch |
| `X86Vnni` | AVX-512 VNNI | VNNI for Q8_0 | K-quants: the AMX split sums by VNNI; Q8_0 AVX2 batch |
| `X86Amx` | AMX-TILE, AMX-INT8 | VNNI and AVX-512BW rows | TDPBSSD tiles |
| `ArmNeon` | NEON | widened byte products | row by row |
| `ArmDot` | SDOT | four byte products per lane | row by row |
| `ArmSme` | SME, SME_I8I32 | dot rows | SMOPA tiles |

`kernels::best` takes the last class in `BUILT` the CPU and its OS run.
AMX needs the OS grant of the tile state; on a Linux host
`tide_bench` asks for it (`arch_prctl(ARCH_REQ_XCOMP_PERM)`), and the
The XCR0 of NØNOS kernel does not enable it, so there the class stays off.

On x86-64 the K-quant row kernels ask for every cache line of the block
twelve blocks ahead (`kernels::x86::ahead`). One thread does not keep
enough loads in flight to read at the rate of the memory on its own; without
the prefetch, Q4_K decoding spent 18% of its kernel time waiting on a
the last load of block (perf on the bench host, commit c87fbea2c).

The AMX kernels issue four tile products, each into its own sum tile,
before storing any (`kernels::x86_amx_four`), so the unit does not wait on
a store it would read straight back.

Without AMX, the VNNI class forms the K-quants' block sums sixteen
activations to a register: the packed batch holds sixteen activations'
four bytes side by side, so one broadcast weight dword meets all of them
in one `vpdpbusd`. Each sub-block of a row is summed and then multiplied
by its scale, half the products of the tile unit hi and lo runs: Q4_K
nibbles as they are (`kernels::x86_vnni_k4`), Q6_K values plus 32, the
32 taken back out from the activations' sub-block sums, which the packed
batch carries once (`kernels::tiles_sums`, `kernels::x86_vnni_q6`). The
AMX kernels' fold and store follow unchanged.

## Sampling

`sample::sample` ranks candidates by logit, the lower id first among
equals, keeps `top_k`, weighs them by `exp((l - max) / T)`, cuts at
`top_p` of the total and draws with SplitMix64 keyed by the seed and the
absolute position. The draw depends on nothing else, so a speculative
wave, a hibernated session and a replay all draw the same tokens.
Candidates whose weight is below 2^-24 cannot change a running sum that
starts at 1, so they are dropped before ranking; a test holds the result
to the full ranking of the spec.

## Caches

The KV cache of a session holds 16, 8 or 4 bits a value (`kv`). The 4-bit
width keeps keys at 8 bits (Q8_0) and values at 4 (Q4_0): 4-bit keys
agreed with the top of f16 token at 58% of positions, against 95.3% for this
form (`tide-kv`, gate M5). A shared prefix is run once; sessions on it
read its positions from its cache and hold only their own.

## Why

- **One read for every session.** A decoding step on a CPU is bound by
  reading the weights, so sharing the read is what makes many agents
  cheap.
- **Bit-identical classes.** Receipts are checked by re-running a request
  on another machine; that works only if every class gives the same
  bits.
- **No threads in the engine.** The capsule and the host bench run the
  same code with different pools, so a host measurement is a measurement
  of the engine the capsule runs.

## Measured and kept

- **Q4_K scales and minimums four bytes at a time.** `q4_k::scales_mins`
  unpacks the twelve bytes as three 32-bit words, masks keeping each
  the bits of the byte to itself, in place of sixteen byte steps with branches;
  integers, so the bits of every class are as before (checked against the
  byte rule for every byte value in every place). tg128 on the VNNI
  class, 4 threads, six pairs: 18.71 to 19.22 tok/s (+2.7%, four
  faster), llama.cpp no-AMX build at 20.7-21.4 in the same loop.

## Measured and set aside

Each was bit-exact and measured in interleaved pairs at pp2048 on an
x86-64 KVM guest with AVX-512 VNNI, 4 threads, against the code before
it; none won, so none is in the engine.

- **Q4_K sums eight rows at a time.** Eight rows against two groups,
  each sub-block scaled sums added into the tile in memory, saves
  activation loads but adds a read and a write of the tile per
  sub-block: `tide-kernels` Q4_K fell from about 127 to 108-112 G
  products/s, and pp2048 from 122.1 to 116.4 tok/s (one pair of three
  faster). The register-held four rows by two groups stays.
- **Fused multiply-add in attention.** The two-query scores and value
  weighing on `vfmadd` left their profile shares unchanged (10.0% and
  9.4%) and pp2048 at 137.2 against 136.5 tok/s: attention is not bound
  by floating-point issue, so changing the bits of every class buys nothing.
- **512-bit attention.** Two keys to a register in the scores and
  sixteen outputs a lane group in the weighing: shares 10% to 10% and
  9.2% to 8.0%, pp2048 within noise.
- **Skipping the zeroing of reused buffers.** The most an engine-held
  buffer stash could save, measured by not zeroing at all: pp2048 126.5
  to 129.9 tok/s (two pairs of three), pp512 149.6 to 146.3; within the
  spread, so no stash.
- **Reshaping attention.** Where the time of the attention goes, by elimination
  on a guest without hardware counters: the footprint of the score matrix is
  not it (4, 8 and 16 rows a task, about 190, 380 and 770 KB of scores:
  the two-query scores stay at 11.4, 11.2 and 11.0% of pp2048 and the
  value weighing at 10.0, 9.9 and 10.5%), nor the decoding of keys and
  values (about 1.3%). The compiled scores loop is tight: per key one
  load, one address add and two multiplies and adds, about 58 µops for
  every 32 floating-point operations. On this core one thread issues
  about 58 G lane operations a second on 256-bit registers and about 74
  on 512-bit ones, each 512-bit operation about 1.6 times as slow, which
  is why wider registers and fused multiply-add moved nothing. A
  flash-style tile would save memory round trips, not operations, and
  its running softmax changes the order of the sums and so every class
  bits. Attention runs near the issue rate for its operation count: a
  later attempt has to start from fewer operations and keep the bits.
- **AMX Q6_K with every tile per pair of groups.** The restructure that
  gave AMX Q4_K 9.8% made Q6_K slower: pp2048 on the AMX class 143.5 to
  132.9 tok/s (no pair of three faster), so AMX Q6_K keeps taking a tile
  at a time.
- **No zero hi tile in VNNI fold.** VNNI K-quant sums pass the AMX
  fold a hi tile of zeros, so each row loads, shifts and adds nothing;
  skipping that keeps the bits. Removing the whole Q4_K fold bounds the
  gain at 6.7% (116.9 to 124.7 tok/s), but skipping the zero tile gave
  pp2048 122.4 to 123.4 over six pairs (four faster): within the spread.
  Written with a closure the loads lost their target features and it
  was 7% slower, a trap for later folds.
- **Four Q4_K rows at a time when decoding.** Four rows against the one
  activation, their weights read as four streams and their block terms
  folded side by side in a 128-bit register (bit for bit the row
  kernel): tg128 fell from about 20 to 15-16 tok/s on the VNNI and
  AMX classes, three pairs each, with and without closures. The row
  kernel prefetches 0x700 bytes ahead of the row it reads; four rows
  864 bytes apart put that inside rows already being read, so the
  prefetch no longer runs ahead. Prefetching the next four rows' block
  in its place narrowed the loss but kept it: VNNI 18.78 to 17.58 and
  AMX 18.73 to 17.10 tok/s, no pair of six faster. One row at a time
  stays, for Q6_K too.
- **The queries, keys and values (and the gate and up) in one hand-out
  when decoding.** Every row of the three (or two) tensors in one pool
  job, cutting the workers' meetings from 7 to 4 a layer, bit for bit
  the same rows: tg128 on the VNNI class, 4 threads, six pairs, 18.62
  to 17.99 tok/s (one pair faster), with llama.cpp no-AMX build at
  20.4-21.8 in the same loop. The job went through `pool::each`, one
  item a hand-out and its lists built per call; a later attempt should
  hand out sixteen-row slices as `multiply` does. This guest allows 4
  threads, so the case for many threads is untested here.
