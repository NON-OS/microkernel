# surface_ring_proofs

Model-checked proofs for the shared-memory ring and doorbell of [nonos_surface](../nonos_surface/README.md). The ring source is mounted unchanged over the atomics of `loom` ([`lib.rs:20`](src/lib.rs#L20 "ring_sync")), and `loom` runs every interleaving of producer and consumer that the memory model allows, so a lost record or a lost wake shows as a failure or a deadlock. It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/nonos_surface` (4 files) | [`lib.rs:25`](src/lib.rs#L25 "ring_error"), [`lib.rs:29`](src/lib.rs#L29 "ring_header"), [`lib.rs:33`](src/lib.rs#L33 "ring") and 1 more |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "nonos_surface") | Swaps in `loom` atomics and mounts `ring.rs`, `ring_header.rs`, `ring_error.rs` and `doorbell.rs` |

## What it proves

- [`ring_tests.rs`](src/ring_tests.rs#L17 "batching") (11 tests): on one thread inside `loom::model`: a shape it cannot index is refused, records arrive whole and in order, a full ring refuses until released, counters wrap without loss, a head past capacity or a tail ahead of the head is corrupt and moves nothing, bit 31 of the tail moves no index, and the doorbell rings an armed consumer once
- [`model_tests.rs`](src/model_tests.rs#L17 "interleaving") (2 tests): on two threads, every interleaving: a stream longer than the ring arrives whole and in order, and a consumer asleep on the doorbell is always woken

## Run it

```sh
cargo test --manifest-path userland/surface_ring_proofs/Cargo.toml
```

Not run here on 2026-12-14: `loom` 0.7 is not in the offline registry of this environment, so the build stopped at dependency resolution. The crate builds the dev profile at `opt-level = 3` because `loom` exploration is slow unoptimised ([`Cargo.toml`](Cargo.toml#L21 "opt-level")).
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- `loom` checks the C11 memory model on the host; it does not prove the same code on aarch64 or riscv64 hardware ordering.
- Two threads only: one producer and one consumer. Several producers on one ring are not modelled.
- Mapping the ring between processes is not covered; the proofs share it as ordinary memory.
