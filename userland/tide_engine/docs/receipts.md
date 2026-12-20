# tide_engine: gate M11, deterministic receipts

Why a deterministic session gives the same tokens on any machine, and what its receipt holds.

## Gate M11: deterministic receipts

The tokens of a deterministic session depend only on the model, its input,
its seed and its sampling settings: every kernel class forms the same
bits (gate M2), the result of a row does not depend on its neighbours in a wave
or on the thread count, and the draw of the sampler depends only on the seed
and the position. The receipt names the CPU class it ran on and holds
nothing else that varies between machines.

Qwen3-0.6B Q8_0 (digest 9465e63a...), 4 sessions with seeds 1 to 4, 24
tokens each sampled at temperature 0.7, top-k 40, top-p 0.9 (`tide-det`);
"receipts" is SHA-256 over the four receipt digests, "outputs" over the
four output digests:

| Run | Receipts | Outputs |
|---|---|---|
| x86-64, AVX2, process 1 | 45b421347482c99d | dd3b7262c9d7e9ab |
| x86-64, AVX2, process 2 | 45b421347482c99d | dd3b7262c9d7e9ab |
| x86-64, AVX2, streamed through the tide | 45b421347482c99d | dd3b7262c9d7e9ab |
| x86-64, AVX-512BW | fd86713889656935 | dd3b7262c9d7e9ab |
| x86-64, AVX-512 VNNI | a415deaeb965d3f0 | dd3b7262c9d7e9ab |
| x86-64, AMX | d9603b05270b7fd2 | dd3b7262c9d7e9ab |
| x86-64, scalar | d5f4988c86cf7220 | dd3b7262c9d7e9ab |
| aarch64 (QEMU 8.2 user mode), scalar | d5f4988c86cf7220 | dd3b7262c9d7e9ab |
| aarch64 (QEMU 8.2 user mode), NEON | 9522e5c353b6b416 | dd3b7262c9d7e9ab |
| aarch64 (QEMU 8.2 user mode), dot | c02023c8a29f5da4 | dd3b7262c9d7e9ab |

Two processes of one class give identical receipts, resident or
streamed. Every class gives the same tokens, its receipts differing only
in the class they name; and the scalar class gives the same receipts on
aarch64 as on x86-64. Two physical machines of one class are not part of
this evidence; the design and these runs predict they agree.

A receipt is checked by re-execution through its inference record (the
engine ABI `record`): the receipt whole, the kernel of the engine set
(`kernels::KERNEL_SET`), and the digests of the prompt of the request and of
the whole context, followed by the context and output tokens. Its digest
is BLAKE3 under the domain `NONOS.engine.inference.v1`, which the receipt
the build link lists of the chain; a bundle attaches the record. This is proof by
re-execution, not a zero-knowledge proof of inference. `replay` answers a
match or the index of the first output token that differs
(`first_divergence`, which the proofs hold to every pair of streams of up
to four tokens over two values), and refuses a record whose streams are
not the ones it names, one of a fast-mode request, and one of another
kernel set.

The jury run: `tide-det` on Qwen3-0.6B, 8 deterministic sessions of 24
tokens on the AVX2 class, wrote 8 records; `tide-replay`, a separate
process, re-ran them on other classes and reports the determinism rate,
the records that re-ran byte for byte out of those given:

| Jury | Determinism rate |
|---|---|
| x86-64, scalar | 8 of 8 |
| x86-64, AMX | 8 of 8 |
| x86-64, VNNI, streamed through the tide | 8 of 8 |
| x86-64, scalar, a record with one output token changed | 0 of 1 |

A record with one output token changed fails its stream check, and one
given the file of another model is refused for naming another model. The
proofs re-run records of the second request of a session, sampled, at the f16
and 4-bit widths, show a changed output diverges at the token it changed,
refuse fast-mode and other-kernel-set records, and read a record through
the bytes of the service. A jury that is a second physical machine, on the
booted image, is not part of this evidence.
