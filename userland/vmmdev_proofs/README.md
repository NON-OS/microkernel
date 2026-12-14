# vmmdev_proofs

Host proofs for the VirtualBox guest device driver ([capsule_driver_vmmdev](../capsule_driver_vmmdev/README.md)). Every driver file is the shipping source, mounted by path; only the broker under them is the [shim](libc_shim/README.md), and the request port is answered by a model of VMMDev ([`lib.rs`](src/lib.rs#L17 "VirtualBox")). The model carries requests out as `VMMDev.cpp` does, with the event page and the host pointer behind its mouse integration switch ([`mod.rs`](src/model/mod.rs#L17 "VirtualBox")). It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/capsule_driver_vmmdev` (12 files) | [`lib.rs:23`](src/lib.rs#L23 "constants"), [`lib.rs:25`](src/lib.rs#L25 "discover"), [`lib.rs:28`](src/lib.rs#L28 "post") and 9 more |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "VirtualBox") | Mounts the driver files and declares model, setup and tests |
| [`mod.rs`](src/setup/mod.rs#L17 "command") | The driver setup files by path, with the command bits public |
| [`mod.rs`](src/model/mod.rs#L17 "VirtualBox"), [`host.rs`](src/model/host.rs#L17 "device") | VMMDev state: event page and pending flag, what the guest has told it, the host pointer |
| [`requests.rs`](src/model/requests.rs#L17 "Carrying"), [`carry.rs`](src/model/carry.rs#L17 "request") | A request checked by header and exact size for its type, then carried out: guest info, host version 7.0.20, filter, capabilities, mouse features, events |
| [`pointer.rs`](src/model/pointer.rs#L17 "positions") | A host move kept for the guest when it takes absolute positions with integration on; otherwise PS/2 motion |
| [`util.rs`](src/tests/util.rs#L17 "device") | A guest device and a driver up on it |

## What it proves

- [`bring_up.rs`](src/tests/bring_up.rs#L17 "introduction") (3 tests): the introduction against a host that answers as VirtualBox does
- [`pure.rs`](src/tests/pure.rs#L17 "functions") (2 tests): which functions are taken, and the fixed request sizes
- [`refusals.rs`](src/tests/refusals.rs#L17 "refusing"), [`refusals_maps.rs`](src/tests/refusals_maps.rs#L17 "request") (6 tests): a refused grant or page gives back what was taken before it, newest first, and nothing else
- [`refusals_host.rs`](src/tests/refusals_host.rs#L17 "device") (3 tests): a device that is not VMMDev, or a host that will not take the guest, leaves integration off so the PS/2 pointer keeps moving
- [`serve.rs`](src/tests/serve.rs#L17 "absolute"), [`serve_filter.rs`](src/tests/serve_filter.rs#L17 "positions") (5 tests): a host move is read and posted in the absolute range once per position; nothing is posted for events never asked for or with integration off

## Run it

```sh
cargo test --manifest-path userland/vmmdev_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 19 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- VMMDev is a model written from the VirtualBox device code; no test here runs under VirtualBox.
- Only the pointer and the requests the driver makes are modelled; the driver has no HGCM, shared folder or clipboard code, so none is proved.
