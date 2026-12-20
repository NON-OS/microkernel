# tide_engine: gate M3 and the engine

Streaming a model larger than memory a wave at a time, and the ABI semantics of `engine::Engine`.

## Gate M3: a model larger than memory, a wave at a time

`tide::wave` reads the model a unit at a time (each layer, then the output
matrix in row chunks no larger than a layer), applies each unit to every
row of the wave, and reads the next unit while one computes. Memory holds
two units, the rows' hidden states and the caches. The proofs show a
streamed wave gives the resident forward the bits of the pass, reads every unit
exactly once, and never has more than two in flight. On a host the reader
(`tide_bench::direct`) uses O_DIRECT, so no byte comes from the page cache;
in NONOS the same trait is the DMA of the NVMe driver (gate M9).

Qwen3-32B Q4_K_M (`Qwen3-32B-Q4_K_M.gguf`, 19762149024 bytes, the pinned
SHA-256 `efd971561896866f0e910cce52761ca77b1b138090c7f15fe284676d57d1f689`)
on the bench host, which has 15 GiB of memory, 4 threads (`tide-wave`):

| | |
|---|---|
| Units per wave | 67 (64 layers, 3 output chunks), largest 295.1 MiB |
| Read per wave | 18424 MiB |
| Tokens of session 0 | 151667 198 32313 (`<think>`, newline, `Okay`) |

| Sessions | Tokens per decode wave | Prefill rows | Peak memory |
|---|---|---|---|
| 1 | 1 | 20 | 948 MiB |
| 8 | 8 | 160 | 1089 MiB |
| 32 | 32 | 640 | 1489 MiB |

The model is a third larger than the memory of the machine and runs in 0.9 to
1.5 GiB. A decode wave reads the whole model once whatever rides it: 32
sessions get 32 tokens from the read that gives one session one. On this
the drive a decode wave of host takes 10.4 s with 8 or 32 sessions riding it,
3.06 tok/s at 32.

The matrices of a wave meet many rows at once, so K-quant weights are unpacked
once per block and met by every row (`kernels::batch`), the rows taken 32
at a time so they stay in cache, and the terms of each row are added by the
same fold steps as those of a lone row: the proofs hold every class batched
kernel to the single-row bits for batches of 1 to 33. One read of the
weights serves every session riding the wave.

## The engine

`engine::Engine` is the ABI semantics over one model: sessions with their
caches, one request each, `step` running one wave of every session with
work (all wave and interactive sessions, background ones while there is
room, in session order) and sampling at each position as the ABI
specifies, `poll`, `cancel`, and a receipt for each finished request. A
`Runner` decides where the weights are: `Resident` or `Streamed` through
the tide. The proofs show the receipt of a request is the same alone, beside
three other sessions, in a reused cache slot and through the tide, and
that every refusal the ABI page names happens.

Each second the service writes a record for each model to the NONOS
event log (NEVL kind `engine_stats`, 0x0401, from the engine source):
the share of the second spent in waves, tokens per second, the context
the sessions hold against what they could hold, the memory the weights
take, and the name of the model. `engine::stats` forms the body exactly as
abi/event_log.toml lays it out; framing and chaining the record are the
those of event log, and the host `log` hands it there.
