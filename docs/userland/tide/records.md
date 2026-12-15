# Receipts, inference records and replay

This page is for someone checking a claim Tide makes about tokens it
produced. It describes what a receipt binds, what an inference record
adds, and how a second machine re-runs a record to check it. The bytes
are pinned in `abi/engine.toml` (`receipt_v1`, `inference_record_v1`,
`replay_v1`, `replay_verdict_v1`).

## What a receipt binds

`receipt` (op 11) returns the 320-byte `receipt_v1` of a finished
request. It names, by SHA-256:

| Field | What it is |
|---|---|
| `model_sha256`, `fitted_sha256`, `adapter_sha256`, `draft_sha256` | The models and adapter that made the tokens; zero where none |
| `prefix` | The shared prefix the session opened on |
| `input_sha256` | The session whole context with the new input, prefix included |
| `output_sha256` | The tokens produced, as u32 little-endian |
| `digest` | SHA-256 of the first 288 bytes of the receipt |

It also holds the CPU class, the engine version, the seed, the sampling
settings, the cache width, the token counts, the start position and how
the request ended. Nothing in it depends on time or on which other
sessions shared a wave. The engine signs nothing; the signed
statement of a machine carries these digests.

## What a record adds

`record` (op 13) returns the 408-byte `inference_record_v1` head, then the
context before the output (`start_position + n_input` tokens) and the
output. The head holds the receipt whole, the kernel of the engine set
(`kernels::KERNEL_SET`) and the SHA-256s of the prompt and of the whole
context. Its digest is BLAKE3 of the domain `NONOS.engine.inference.v1`
followed by the head; that digest is what the receipt chain build link
lists (`abi/receipt_chain.md`, link 3).

Only the process whose session holds the request reads its record
(`service::finished`); a receipt is any to check. The engine keeps a
the record of the request until the next submit of the session.

## How a record is checked

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant A as Machine A
    participant J as Machine B (jury)
    A->>A: deterministic request, receipt and record
    A->>J: record head, context and output tokens
    J->>J: streams hash to the digests of the head?
    J->>J: same model, deterministic mode, same kernel set?
    J->>J: fresh session, receipt seed, sampling and cache width
    J->>J: run the context for n_output tokens, no stop tokens
    J-->>A: replay_verdict_v1: matched, first_diverging
```

`replay` (op 14) re-runs a record on a model handle and answers
`matched` or the index of the first output token that differs
(`first_diverging`). It refuses with `EINVAL` a record whose streams are
not the ones its head names, one of a fast-mode request and one that
names another model, and with `ENOSYS` one made with another kernel set.

This is proof by re-execution, not a zero-knowledge proof of inference.

## Why a record re-runs on another machine

A deterministic session tokens depend only on the model, the context,
the seed and the sampling settings ([design.md](design.md)):

- every kernel class forms the same bits as the scalar one, because
  integer block sums are exact and every class folds them with the same
  float steps (`kernels::fold`);
- the result of a row does not depend on its neighbours in a wave or on the
  number of threads;
- the draw of the sampler depends only on the seed and the absolute position.

So a record made on AVX2 re-runs on scalar, AMX or SDOT. The receipt
names the class it ran on, so receipts of two classes differ in that
field while their outputs agree.

## Evidence

From `userland/tide_engine/README.md`, gate M11, on the 4-vCPU Xeon bench
host: Qwen3-0.6B Q8_0, 8 deterministic sessions of 24 tokens on the AVX2
class wrote 8 records (`tide-det`); `tide-replay`, a separate process,
re-ran them:

| Jury | Records that re-ran byte for byte |
|---|---|
| x86-64, scalar | 8 of 8 |
| x86-64, AMX | 8 of 8 |
| x86-64, VNNI, streamed through the tide | 8 of 8 |
| aarch64 under QEMU 9.2 user mode, dot | 8 of 8 |

`tide_engine_proofs` re-runs records of a session second request,
sampled, at the f16 and 4-bit widths; shows that a changed output token
diverges at that token; and refuses fast-mode and other-kernel-set
records.

On a booted image the class pass of the gate re-runs every request it made
and writes `[TIDE-GATE] <class> <model>: determinism rate <k> of <n>`;
the ladder `--twice` boots each class twice and counts the records
whose digests agree (`summary.md`, Bd).

## Limits

- The jury above is one host across classes and processes, and QEMU user
  mode; a second physical machine on a booted image is not part of it.
