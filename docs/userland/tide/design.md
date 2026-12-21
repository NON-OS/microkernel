# Tide design

This page is for someone changing the engine. It describes how one wave
runs a model and how each step keeps its result the same whatever shares
the wave, however many threads run it and whichever CPU class computes
it. The code is in `userland/tide_engine/src`
([`src/lib.rs:20`](../../../userland/tide_engine/src/lib.rs#L20 "no_std")).

## Parts

- [A wave, a matmul, and why results do not depend on the batch](design-wave.md)
- [Kernel classes, sampling, a session that moves, and caches](design-kernels.md)

## Why

- **One read for every session.** A decoding step on a CPU is bound by
  reading the weights, so sharing the read is what makes many agents
  cheap ([`tide/mod.rs:16`](../../../userland/tide_engine/src/tide/mod.rs#L16 "memory")).
- **Bit-identical classes.** Receipts are checked by re-running a request
  on another machine; that works only if every class gives the same
  bits ([`tide_engine_proofs/README.md:18`](../../../userland/tide_engine_proofs/README.md#L18 "scalar")).
- **No threads in the engine.** The capsule and the host bench run the
  same code with different pools, so a host measurement is a measurement
  of the engine the capsule runs ([`pool/chunks.rs:19`](../../../userland/tide_engine/src/pool/chunks.rs#L19 "Pool"),
  [`src/workers.rs:34`](../../../userland/capsule_tide/src/workers.rs#L34 "MOST")).

## Measured

The current speed of the engine on each class against llama.cpp, with the
commands: [measured.md](measured.md).
