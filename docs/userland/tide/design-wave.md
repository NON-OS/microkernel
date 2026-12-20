# Tide design: a wave and a matmul

How one wave runs a model, how a matmul is computed, and why a result does not depend on what shares the batch; part of [Tide design](design.md).

## A wave

`engine::Engine::step` gathers every session with work into one batch of
rows (wave and interactive sessions, background ones while slots are
free, in session order) and hands it to the `Runner` of the model. The runner
applies each layer to every row before the next layer is needed, then
the output matrix, and the engine samples the logits of each row.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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
