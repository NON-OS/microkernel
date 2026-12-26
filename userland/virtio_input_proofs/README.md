# virtio_input_proofs

Host proofs for the virtio-input driver ([capsule_driver_virtio_input](../capsule_driver_virtio_input/README.md)). The driver files are the shipping source, mounted by path; only the keyboard layout source, which asks the policy store, is replaced by a per-thread setting ([`lib.rs`](src/lib.rs#L17 "proofs")). The proofs run the event queue over host memory, Linux input events into reports and posts, the keyboard against the scan tables of the PS/2 driver, and the absolute-range scaling of libc. Libc calls go to the [shim](libc_shim/README.md). It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/capsule_driver_ps2_input` (2 files) | [`ps2.rs:20`](src/ps2.rs#L20 "set1"), [`ps2.rs:22`](src/ps2.rs#L22 "set1_e0") |
| `userland/capsule_driver_virtio_input` (11 files) | [`userland/virtio_input_proofs/src/lib.rs:25`](src/lib.rs#L25 "constants"), [`userland/virtio_input_proofs/src/lib.rs:27`](src/lib.rs#L27 "dma"), [`userland/virtio_input_proofs/src/lib.rs:33`](src/lib.rs#L33 "events") and 8 more |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "proofs") | Mounts the driver files and declares the replaced pieces and tests |
| [`mod.rs`](src/init/mod.rs#L17 "configuration") | The configuration reads, without the handshake that needs a device |
| [`mod.rs`](src/keyboard/mod.rs#L17 "keyboard"), [`active.rs`](src/keyboard/active.rs#L17 "shipping") | The keyboard files with `active` replaced by a per-thread layout |
| [`ps2.rs`](src/ps2.rs#L17 "included") | The PS/2 driver scan set 1 tables, mounted so the virtio keyboard is held to them |
| [`ring_page.rs`](src/tests/ring_page.rs#L17 "memory") | A ring page in host memory and the device side of the used ring |

## What it proves

- [`ring.rs`](src/tests/ring.rs#L17 "memory") (2 tests): with the test as the device, every descriptor is aimed at its own buffer, each used element is read once, and the indices wrap past 65535
- [`grant.rs`](src/tests/grant.rs#L17 "shorter") (2 tests): an event queue grant shorter than the ring is refused and given back
- [`master_order.rs`](src/tests/master_order.rs#L2 "mastering") (2 tests): read from the shipping setup: the claim asks for decode alone, and Bus Master comes on only after the reset and before the ring is handed over
- [`report.rs`](src/tests/report.rs#L17 "positions"), [`report_mouse.rs`](src/tests/report_mouse.rs#L17 "Relative") (5 tests): positions are scaled from the device range, motion and wheel summed, buttons queued, the report handed over on `SYN_REPORT` and dropped on `SYN_DROPPED`; relative devices and both wheel forms
- [`pointer.rs`](src/tests/pointer.rs#L17 "finished") (2 tests): a finished report goes on the ring position first, then motion, wheel and each button
- [`axes.rs`](src/tests/axes.rs#L17 "configuration"), [`scale.rs`](src/tests/scale.rs#L17 "absolute") (4 tests): axis ranges are read as `virtio_input_config` answers `ABS_INFO`, and libc absolute scaling holds
- [`codes.rs`](src/tests/codes.rs#L17 "keyboard"), [`keyboard.rs`](src/tests/keyboard.rs#L17 "resolved"), [`keyboard_once.rs`](src/tests/keyboard_once.rs#L17 "consumed") (7 tests): Linux key codes 1 to 88 are scan set 1 make codes and higher ones its E0 keys; keys resolve through the layout with shift and caps, and act-once keys do not repeat

## Run it

```sh
cargo test --manifest-path userland/virtio_input_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 24 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- `master_order` reads the setup source as text, because it calls the broker and no host model of the broker exists here.
- The layout source from the policy store is replaced, so layout selection itself is not proved.
- Multitouch and tablet pressure events are not covered by these tests.
