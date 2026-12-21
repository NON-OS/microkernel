# Receipts, inference records and replay

This page is for someone checking a claim Tide makes about tokens it
produced. It describes what a receipt binds, what an inference record
adds, and how a second machine re-runs a record to check it. The bytes
are pinned in `abi/engine.toml` (`receipt_v1`, `inference_record_v1`,
`replay_v1`, `replay_verdict_v1`; [`abi/engine.toml:294`](../../../abi/engine.toml#L294 "[replay_verdict_v1]")).

## What a receipt binds

`receipt` (op 11) returns the 320-byte `receipt_v1` of a finished
request ([`abi/engine.toml:225`](../../../abi/engine.toml#L225 "[receipt_v1]")). It names, by SHA-256:

| Field | What it is |
|---|---|
| `model_sha256`, `fitted_sha256`, `adapter_sha256`, `draft_sha256` | The models and adapter that made the tokens; zero where none ([`src/receipt.rs:30`](../../../userland/tide_abi/src/receipt.rs#L30 "model_sha256")) |
| `prefix` | The shared prefix the session opened on ([`src/receipt.rs:34`](../../../userland/tide_abi/src/receipt.rs#L34 "prefix")) |
| `input_sha256` | The session whole context with the new input, prefix included ([`abi/engine.toml:223`](../../../abi/engine.toml#L223 "input_sha256")) |
| `output_sha256` | The tokens produced, as u32 little-endian ([`abi/engine.toml:254`](../../../abi/engine.toml#L254 "LE")) |
| `digest` | SHA-256 of the first 288 bytes of the receipt ([`abi/engine.toml:223`](../../../abi/engine.toml#L223 "SHA-256"), [`abi/engine.toml:248`](../../../abi/engine.toml#L248 "digest")) |

It also holds the CPU class, the engine version, the seed, the sampling
settings, the cache width, the token counts, the start position and how
the request ended. Nothing in it depends on time or on which other
sessions shared a wave ([`abi/engine.toml:222`](../../../abi/engine.toml#L222 "deterministic")). The engine signs nothing; the signed
statement of a machine carries these digests.

## What a record adds

`record` (op 13) returns the 408-byte `inference_record_v1` head
([`abi/engine.toml:264`](../../../abi/engine.toml#L264 "[inference_record_v1]")), then the
context before the output (`start_position + n_input` tokens) and the
output. The head holds the receipt whole, the kernel of the engine set
(`kernels::KERNEL_SET`, [`kernels/mod.rs:120`](../../../userland/tide_engine/src/kernels/mod.rs#L120 "KERNEL_SET")) and the SHA-256s of the prompt and of the whole
context. Its digest is BLAKE3 of the domain `NONOS.engine.inference.v1`
followed by the head ([`abi/engine.toml:278`](../../../abi/engine.toml#L278 "NONOS.engine.inference.v1")); that
digest is what the receipt chain build link lists (`abi/receipt_chain.md`,
link 3, [`abi/receipt_chain.md:24`](../../../abi/receipt_chain.md#L24 "Link")).

Only the process whose session holds the request reads its record
(`service::finished`, [`service/finished.rs:39`](../../../userland/tide_engine/src/service/finished.rs#L39 "caller"));
a receipt is any to check. The engine keeps the record of the request until
the next submit of the session.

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
names another model, and with `ENOSYS` one made with another kernel set
([`abi/engine.toml:286`](../../../abi/engine.toml#L286 "EINVAL"), [`abi/engine.toml:288`](../../../abi/engine.toml#L288 "ENOSYS")).

This is proof by re-execution, not a zero-knowledge proof of inference
([`abi/receipt_chain.md:26`](../../../abi/receipt_chain.md#L26 "zero-knowledge")).

## Why a record re-runs on another machine

A deterministic session tokens depend only on the model, the context,
the seed and the sampling settings ([design.md](design.md)):

- every kernel class forms the same bits as the scalar one, because
  integer block sums are exact and every class folds them with the same
  float steps (`kernels::fold`, [`kernels/fold.rs:80`](../../../userland/tide_engine/src/kernels/fold.rs#L80 "q8_0_term"));
- the result of a row does not depend on its neighbours in a wave or on the
  number of threads ([`pool/tune.rs:22`](../../../userland/tide_engine/src/pool/tune.rs#L22 "width"));
- the draw of the sampler depends only on the seed and the absolute position
  ([`sample/sampler.rs:90`](../../../userland/tide_engine/src/sample/sampler.rs#L90 "sample")).

So a record made on AVX2 re-runs on scalar, AMX or SDOT. The receipt
names the class it ran on, so receipts of two classes differ in that
field while their outputs agree ([`src/receipt.rs:28`](../../../userland/tide_abi/src/receipt.rs#L28 "cpu_class")).

## Evidence

From gate M11 of `userland/tide_engine`, on the 4-vCPU Xeon bench
host: Qwen3-0.6B Q8_0, 8 deterministic sessions of 24 tokens on the AVX2
class wrote 8 records (`tide-det`); `tide-replay`, a separate process,
re-ran them ([`docs/receipts.md:51`](../../../userland/tide_engine/docs/receipts.md#L51 "tide-det")):

| Jury | Records that re-ran byte for byte |
|---|---|
| x86-64, scalar | 8 of 8 ([`docs/receipts.md:58`](../../../userland/tide_engine/docs/receipts.md#L58 "scalar")) |
| x86-64, AMX | 8 of 8 ([`docs/receipts.md:59`](../../../userland/tide_engine/docs/receipts.md#L59 "AMX")) |
| x86-64, VNNI, streamed through the tide | 8 of 8 ([`docs/receipts.md:60`](../../../userland/tide_engine/docs/receipts.md#L60 "VNNI")) |
| aarch64 under QEMU 9.2 user mode, dot | 8 of 8 |

`tide_engine_proofs` re-runs records of a session second request,
sampled, at the f16 and 4-bit widths; shows that a changed output token
diverges at that token; and refuses fast-mode and other-kernel-set
records ([`tests/records.rs:32`](../../../userland/tide_engine_proofs/src/tests/records.rs#L32 "records_replay"),
[`tests/records.rs:88`](../../../userland/tide_engine_proofs/src/tests/records.rs#L88 "first_divergence_on_every_small_pair")).

On a booted image the class pass of the gate re-runs every request it made
and writes `[TIDE-GATE] <tier>: determinism rate <k> of <n> records re-ran
byte for byte` ([`src/gate_replay.rs:54`](../../../userland/capsule_tide/src/gate_replay.rs#L54 "TIDE-GATE"));
the ladder `--twice` boots each class twice and counts the records
whose digests agree (`summary.md`, Bd, [`nonos_tide_ladder/summary.py:53`](../../../tools/nonos_tide_ladder/summary.py#L53 "twice")).

## Limits

- The jury above is one host across classes and processes, and QEMU user
  mode; a second physical machine on a booted image is not part of it
  ([`docs/receipts.md:35`](../../../userland/tide_engine/docs/receipts.md#L35 "physical")).
