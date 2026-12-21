# The engine ABI: deterministic mode, receipts, records and status

This page covers deterministic mode, the receipt of each request, inference records and the status counters.

## Deterministic mode

A deterministic session gives the same tokens for the same models, session
tokens, seed and sampling settings on any machine. Every CPU class computes
the same bits: the integer block sums of a quantized dot product are exact
whichever instructions form them, and the float steps that follow run the
same scalar code in the same order ([`userland/tide_engine/src/kernels/mod.rs:16-20`](../../userland/tide_engine/src/kernels/mod.rs#L16-L20 "same bits")). The result of a row is the same alone or
in a batch, and the draw of the sampler below depends only on the seed and the
position ([`userland/tide_engine/src/engine/record.rs:16-21`](../../userland/tide_engine/src/engine/record.rs#L16-L21 "alone or in a batch")); the sessions of a wave ride it in session order
([`userland/tide_engine/src/engine/wave_plan.rs:45-50`](../../userland/tide_engine/src/engine/wave_plan.rs#L45-L50 "session order")). A fast-mode request makes no such promise: its record
cannot be checked by re-execution ([`userland/tide_engine/src/engine/record.rs:86-87`](../../userland/tide_engine/src/engine/record.rs#L86-L87 "NotDeterministic")).

## Receipts

`receipt` returns `receipt_v1` for a finished request ([`abi/engine.toml:220-248`](../../abi/engine.toml#L220-L248 "receipt_v1")). It names the model,
fitted model, adapter, draft and prefix by digest; the CPU class and engine
version; the seed and sampling settings; the SHA-256 of the whole
context of the session with the new input, prefix included, and of the tokens it produced; and `digest`, the
SHA-256 of the first 288 bytes. Nothing in it depends on time or on which
other sessions shared a wave, so in deterministic mode two runs on two
machines of one class give byte-identical receipts ([`abi/engine.toml:220-224`](../../abi/engine.toml#L220-L224 "Nothing in it")).

## Inference records

`record` (op 13, [`abi/engine.toml:43`](../../abi/engine.toml#L43 "record"); added to version 1 with nothing before it changed) takes a
request id and returns the inference record of the request:
`inference_record_v1`, then the whole context of the session before the
output of the request (prefix included, `start_position + n_input` tokens) and
the output ([`abi/engine.toml:250-263`](../../abi/engine.toml#L250-L263 "record"), [`userland/tide_engine/src/engine/record.rs:64-65`](../../userland/tide_engine/src/engine/record.rs#L64-L65 "n_context")). The head holds the receipt of the request whole (the model, fitted
model and adapter digests, the seed, the sampling, the CPU class and the
digest of the output token stream), the kernel set of the engine, and the SHA-256s
of the prompt of the request itself (the last `n_input` tokens of the context) and of
the whole context ([`abi/engine.toml:264-273`](../../abi/engine.toml#L264-L273 "inference_record_v1")). Its digest is BLAKE3 of the domain
`NONOS.engine.inference.v1` followed by the 408 bytes of the head ([`abi/engine.toml:275-278`](../../abi/engine.toml#L275-L278 "blake3")); that digest
is what the build link of the receipt chain lists (link 3,
`abi/receipt_chain.md`, [`abi/receipt_chain.md:24`](../../abi/receipt_chain.md#L24 "Link 3")), and a bundle attaches the record itself.

A record is proof by re-execution, not a zero-knowledge proof of
inference ([`abi/receipt_chain.md:24-26`](../../abi/receipt_chain.md#L24-L26 "zero-knowledge")). A machine running an engine of the
same kernel set checks it by running the context as one request of a
fresh deterministic session with the seed of the receipt, sampling and cache
width, for `n_output` tokens with no stop tokens, and comparing the output
token for token: the answer is a match, or the index of the first token
that differs ([`abi/engine.toml:280-288`](../../abi/engine.toml#L280-L288 "replay")). That holds because the result of a row is the same alone or in a
batch, and the draw of the sampler depends only on the seed and the position;
every class computes the same bits, so a record re-runs on any class. A
record of a fast-mode request is not checkable this way. The engine holds
the record of a request until the next submit of the session, and replies `ENOENT`
after that ([`userland/tide_engine/src/engine/record.rs:53-65`](../../userland/tide_engine/src/engine/record.rs#L53-L65 "next submit")).

## Status

`status` returns `status_v1`: waves run, tokens produced, draft tokens
accepted, bytes streamed from the SSD, sessions alive, active and asleep,
models open, and resident and cache bytes ([`abi/engine.toml:301-313`](../../abi/engine.toml#L301-L313 "status_v1")). The Tide gates read these
counters ([`userland/capsule_tide/src/gate_run.rs:78-79`](../../userland/capsule_tide/src/gate_run.rs#L78-L79 "Status")).
