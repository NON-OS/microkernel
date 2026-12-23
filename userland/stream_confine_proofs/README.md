# stream_confine_proofs

Host proofs for the kernel rule that confines a device described by the firmware tree through its `iommus` streams. The kernel verdict and described `iommus` type are mounted unchanged ([`lib.rs`](src/lib.rs#L2 "confining")); the proofs show that a device behind a unit is never left unconfined: it is attached only when every unit named is in service and covers its stream, and refused otherwise. It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `src/hardware/broker/confine` (1 file) | [`lib.rs:8`](src/lib.rs#L8 "verdict") |
| `src/hardware/broker/described` (1 file) | [`lib.rs:5`](src/lib.rs#L5 "iommus") |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L2 "confining") | Mounts `verdict.rs` and the described `iommus` type and re-exports the type at its kernel path |

## What it proves

- [`verdict_tests.rs`](src/verdict_tests.rs#L2 "description") (2 tests): over every description of up to four streams on two units and every choice of units in service, units that share tables and streams covered: unconfined only without `iommus`; attached only when each unit is in service and covers its stream, and two units both share tables; refused otherwise, as is a count past the streams kept
- [`order_tests.rs`](src/order_tests.rs#L2 "described") (2 tests): read from the kernel source: a claim is dispatched by kind, takes every stream or none, is refused rather than unconfined when its unit is not in service, and a release takes every stream out
- [`dart_left_out_tests.rs`](src/dart_left_out_tests.rs#L2 "several") (1 test): a device behind a DART the first boot stage left out of the kernel tree gets no DMA: the claim is refused, never left unconfined

## Run it

```sh
cargo test --manifest-path userland/stream_confine_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 4 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- `order_tests` checks the order of marks in the kernel source text; it does not execute the claim path.
- No IOMMU or DART hardware is modelled; the verdict is a pure function over descriptions.
- Devices found by PCI enumeration rather than a firmware description are outside this crate.
