# tide_engine_proofs

Host proofs for [`tide_engine`](../tide_engine/README.md). The engine
promise is that every output is the same bits on every CPU class, at any
batch and any thread count; these tests are where that promise is held.

## What they build

- `build` writes GGUF files and quantized blocks; `quants` and
  `quants_q5` write blocks the way a quantizer does.
- `tiny` and `tiny_ds` make whole models from them with seeded weights,
  small enough to run in milliseconds.
- `cpu` hands out each class this machine runs, declaring the ones Linux
  must grant (AMX) or report (Arm dot products, SME).

## What they establish

- Every kernel class (scalar, AVX2, AVX-512, VNNI, AMX on x86-64; NEON,
  dot product, SME on aarch64) gives the bits of the scalar class: row kernels,
  batches, tile products, the activation-order store, decoding row
  kernels for every f16 multiplier (`q4k_halves`).
- A batch gives each row the bits it has alone; a prompt in one batch is
  the prompt in steps; the neighbours of a row in a wave change nothing.
- Attention, the exponential (within 2 ulp of libm, checked for every
  float) and the MoE paths agree across classes and thread counts.
- GGUF reading refuses malformed files without panicking.

## Run

```sh
cd userland/tide_engine_proofs && cargo test --release
# aarch64 classes, SME included, under QEMU 9.2 or later:
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -cpu max,sme=on,sme-default-vector-length=64 -L /usr/aarch64-linux-gnu" \
  cargo test --release --target aarch64-unknown-linux-gnu
```

A class the machine does not run is skipped, not failed: a run proves the
classes its CPU has.
