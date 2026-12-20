# The engine ABI: deterministic mode, receipts, records and status

This page covers deterministic mode, the receipt of each request, inference records and the status counters.

## Deterministic mode

A deterministic session tokens depend only on the models, the CPU class,
the session tokens, its seed and the sampling settings. The engine holds
that by computing every row with the kernel set of one CPU class whatever
the machine also offers, by fixed reduction orders that do not depend on
how many sessions share a wave (the kernels are batch-invariant), by fixed
wave slots in ascending session order, and by the sampler above. A fast
session may use any kernel the CPU has and makes no such promise.

## Receipts

`receipt` returns `receipt_v1` for a finished request. It names the model,
fitted model, adapter, draft and prefix by digest; the CPU class and engine
version; the seed and sampling settings; the SHA-256 of the whole
context of the session with the new input, prefix included, and of the tokens it produced; and `digest`, the
SHA-256 of the first 288 bytes. Nothing in it depends on time or on which
other sessions shared a wave, so in deterministic mode two runs on two
machines of one class give byte-identical receipts. The signed
statement of the machine carries these digests; the engine itself signs nothing.

## Inference records

`record` (op 13, added to version 1 with nothing before it changed) takes a
request id and returns the inference record of the request:
`inference_record_v1`, then the session whole context before the
output of the request (prefix included, `start_position + n_input` tokens) and
the output. The head holds the receipt of the request whole (the model, fitted
model and adapter digests, the seed, the sampling, the CPU class and the
digest of the output token stream), the kernel set of the engine, and the SHA-256s
of the prompt of the request itself (the last `n_input` tokens of the context) and of
the whole context. Its digest is BLAKE3 of the domain
`NONOS.engine.inference.v1` followed by the 408 bytes of the head; that digest
is what the build link of the receipt chain lists (link 3,
`abi/receipt_chain.md`), and a bundle attaches the record itself.

A record is proof by re-execution, not a zero-knowledge proof of
inference. A machine of the CPU class of the receipt, running an engine of the
same kernel set, checks it by running the context as one request of a
fresh deterministic session with the seed of the receipt, sampling and cache
width, for `n_output` tokens with no stop tokens, and comparing the output
token for token: the answer is a match, or the index of the first token
that differs. That holds because the result of a row is the same alone or in a
batch, and the draw of the sampler depends only on the seed and the position;
every class computes the same bits, so a record re-runs on any class. A
record of a fast-mode request is not checkable this way. The engine holds
the record of a request until the session next submit, and replies `ENOENT`
after that.

## Status

`status` returns `status_v1`: waves run, tokens produced, draft tokens
accepted, bytes streamed from the SSD, sessions alive, active and asleep,
models open, and resident and cache bytes. These are the counters the Tide
gates are measured with.
