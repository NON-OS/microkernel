# Tide design

This page is for someone changing the engine. It describes how one wave
runs a model and how each step keeps its result the same whatever shares
the wave, however many threads run it and whichever CPU class computes
it. The code is in `userland/tide_engine/src`.

## A wave

`engine::Engine::step` gathers every session with work into one batch of
rows (wave and interactive sessions, background ones while slots are
free, in session order) and hands it to the `Runner` of the model. The runner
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
fixed order too (`kernels::dot8`: eight running sums, each step one fused
multiply-add, added pairwise), and so has the weighing of the values (one
fused multiply-add a key, in key order); `kernels::fused` holds the
rounding every class gives those steps. The exponential of the softmax is tide
(`kernels::exp`): one range reduction and one polynomial, written the same
way in the scalar code and in every class, within 2 units in the last
place of the expf of libm over the scores' range.

`tide_engine_proofs` shows it: a row beside rows of other sessions, or
computed by 1, 2, 3 or 8 threads, has the bits of the row alone; a prompt
run as one batch equals the prompt run a token at a time; and every class
this CPU has equals scalar on rows with every kind of tail.

## Kernel classes

| Class | ISA | Rows one at a time | the batch of a wave |
|---|---|---|---|
| `Scalar` | any | portable Rust | row by row |
| `X86V3` | AVX2, F16C | 256-bit byte products | AVX2 batch, blocks unpacked once |
| `X86Avx512` | AVX-512BW | 512-bit steps | AVX2 batch |
| `X86Vnni` | AVX-512 VNNI | VNNI for Q8_0 | K-quants: the AMX split sums by VNNI; Q8_0 vpdpbusd tiles |
| `X86Amx` | AMX-TILE, AMX-INT8 | VNNI and AVX-512BW rows | TDPBSSD tiles |
| `ArmNeon` | NEON | widened byte products | row by row |
| `ArmDot` | SDOT | four byte products per lane | row by row |
| `ArmSme` | SME, SME_I8I32 | dot rows | SMOPA tiles |
| `Wasm128` | wasm simd128 | byte pairs by i32x4.dot_i16x8 | row by row |

`kernels::best` takes the last class in `BUILT` the CPU and its OS run.
AMX needs the grant of the OS of the tile state; on a Linux host
`tide_bench` asks for it (`arch_prctl(ARCH_REQ_XCOMP_PERM)`), and the
The XCR0 of NØNOS kernel does not enable it, so there the class stays off.

On x86-64 the K-quant row kernels ask for every cache line of the block
twelve blocks ahead (`kernels::x86::ahead`). One thread does not keep
enough loads in flight to read at the rate of the memory on its own; without
the prefetch, Q4_K decoding spent 18% of its kernel time waiting on the
last load of a block (perf on the bench host).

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

## A session that moves

`Engine::depart` takes a session out of an engine as an image and closes
it there; `Engine::arrive` opens it in another engine of the same model
(`userland/tide_engine/src/engine/leave.rs`, `depart.rs`). The image holds
the spec, every token of the context and the request as it stands
(`userland/tide_engine/src/engine/moved.rs`); the cache is not in it. The
tokens of a session depend on its context, its seed and the position
alone, so the engine it arrives in writes the cache again from the context
and goes on with the tokens the first would have made. The image names the
model by its SHA-256 and ends with the SHA-256 of all before it: one that
was changed or cut, or made on another model, opens nothing
(`userland/tide_engine/src/engine/moved_read.rs`). A session on a shared
prefix says how many tokens of its context are the prefix, and arrives on
it, the prefix run again first where it is not held
(`userland/tide_engine/src/engine/arrive_on.rs`). A session asleep moves
without waking (`Engine::depart_from`), its cache taken out of the vault.
The spans a session copies drafts from stay on the machine that granted
them.

## Caches

A session KV cache holds 16, 8 or 4 bits a value (`kv`). The 4-bit
width keeps keys at 8 bits (Q8_0) and values at 4 (Q4_0): 4-bit keys
agreed with the top of f16 token at 58% of positions, against 95.3% for this
form (`tide-kv`, gate M5). A shared prefix is run once; sessions on it
read its positions from its cache and hold only their own. A session that
ends can leave the head of its context as a prefix, its positions copied
and none run again, and a kept prefix gives a shorter head that reads the
positions where they are (`engine/keep.rs`, `kv/head.rs`). Positions many
caches read are counted once in the bytes the engine reports, and freed
when the last cache that reads them goes. A request read from a kept head
makes the tokens the whole prompt makes, at 16, 8 and 4 bits
(`userland/tide_engine_proofs/src/tests/prefix_keep.rs`). A thousand
sessions on one kept prefix of 24 tokens each answer as their whole
prompt alone, and the engine holds the prefix once and each session only
its own positions
(`userland/tide_engine_proofs/src/tests/thousand_agents.rs`).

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

## Measured

The current speed of the engine on each class against llama.cpp, with the
commands: [measured.md](measured.md).
