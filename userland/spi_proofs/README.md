# spi_proofs

Host proofs for the LPSS SPI host capsule ([capsule_driver_spi](../capsule_driver_spi/README.md)). The shipping fact sheet, transfer settings, core exchange, id table and probe run here through `#[path]` against an SSP core modelled from the fact sheet, not from any driver ([`model.rs`](src/model.rs#L2 "modelled")). No other crate depends on it; it is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `src/hardware/inventory` (1 file) | [`ids_tests.rs:6`](src/ids_tests.rs#L6 "spi_host") |
| `userland/capsule_driver_spi` (4 files) | [`lib.rs:5`](src/lib.rs#L5 "core"), [`lib.rs:7`](src/lib.rs#L7 "facts"), [`lib.rs:9`](src/lib.rs#L9 "ids") and 1 more |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L2 "runnable") | Mounts the driver files and declares the model and tests |
| [`model.rs`](src/model.rs#L2 "modelled"), [`model_status.rs`](src/model_status.rs#L2 "register") | The modelled SSP core: frames to SSDR answered after a set latency, RNE, TNF, BSY and ROR from its FIFOs; each status read is a tick |

## What it proves

- [`exchange_tests.rs`](src/exchange_tests.rs#L2 "transfer") (3 tests): a full-duplex transfer in lock step sends every byte and reads every answer in order, drains a stale frame first, and ends instead of hanging on a stalled or dead core
- [`ids_tests.rs`](src/ids_tests.rs#L2 "functions") (3 tests): the driver takes only the LPSS SPI ids, and the kernel inventory ([`spi_host.rs`](src/ids_tests.rs#L4 "spi_host.rs")) spawns it for exactly those ids
- [`prove_tests.rs`](src/prove_tests.rs#L2 "capabilities") (3 tests): a function is taken only when its LPSS capabilities say SPI, before anything is written; readied, chip select is held in software and must read back
- [`reset_tests.rs`](src/reset_tests.rs#L2 "integrated") (1 test): the function leaves reset while the integrated DMA engine stays in reset
- [`settings_tests.rs`](src/settings_tests.rs#L2 "faster") (4 tests): the bit clock never exceeds what a device asked for, a clock below the divider range is refused, and the four SPI modes set polarity and phase

## Run it

```sh
cargo test --manifest-path userland/spi_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 14 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- The core is a model written from the fact sheet; no test here touches LPSS silicon, and the capsule README states what has run on hardware.
- DMA transfers are not exercised: the proofs keep the DMA engine in reset and move every byte through the FIFOs.
- Devices behind the host (SPI HID) are proved in [spi_hid_proofs](../spi_hid_proofs/), not here.
