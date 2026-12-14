# virtio_scsi_proofs

Host proofs for the virtio-scsi driver ([capsule_driver_virtio_scsi](../capsule_driver_virtio_scsi/README.md)) and the shared SCSI serve crate ([nonos_scsi_serve](../nonos_scsi_serve/README.md)). The driver and serve files are the shipping source, mounted by path; only the libc under them is the [shim](libc_shim/README.md), and the device is a model ([`lib.rs`](src/lib.rs#L17 "proofs")). The model answers as QEMU virtio-scsi-pci does: the common configuration from [nonos_virtio](../nonos_virtio/README.md), a device configuration with writable request sizes, and a request queue answered from `nonos_scsi` simulated units ([`mod.rs`](src/model/mod.rs#L17 "answers")). It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/capsule_driver_virtio_scsi` (6 files) | [`lib.rs:23`](src/lib.rs#L23 "constants"), [`lib.rs:25`](src/lib.rs#L25 "discover"), [`lib.rs:27`](src/lib.rs#L27 "hba") and 3 more |
| `userland/nonos_scsi` (1 file) | [`mod.rs:25`](src/model/mod.rs#L25 "sim") |
| `userland/nonos_scsi_serve` (4 files) | [`lib.rs:36`](src/lib.rs#L36 "say"), [`lib.rs:38`](src/lib.rs#L38 "server"), [`lib.rs:40`](src/lib.rs#L40 "units") and 1 more |
| `userland/virtio_transport_proofs` (1 file) | [`mod.rs:27`](src/model/mod.rs#L27 "device") |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "proofs") | Mounts the driver and serve files, re-exports the transport types, declares model and tests |
| [`setup.rs`](src/setup.rs#L17 "handshake") | Mounts the driver handshake; the rest of setup is the broker |
| [`mod.rs`](src/model/mod.rs#L17 "answers"), [`regs.rs`](src/model/regs.rs#L17 "CommonCfg") | The device and the three register regions the driver reaches through `CommonCfg` |
| [`queue.rs`](src/model/queue.rs#L17 "descriptor") | The request queue: each chain read from the driver descriptor table, answered, written back and returned on the used ring |
| [`util.rs`](src/tests/util.rs#L17 "requests") | A device, the driver up on it, and requests built by hand |

## What it proves

- [`handshake.rs`](src/tests/handshake.rs#L17 "features") (5 tests): the bring-up order, features, request sizes, the one request queue, and every refusal
- [`scan.rs`](src/tests/scan.rs#L17 "targets") (6 tests): targets are scanned in target then LUN order, each unit kind told apart, the LUN field each request carries, and what is left named
- [`io.rs`](src/tests/io.rs#L17 "adapter") (11 tests): the chains each block wire op sends, the bytes they move, and what each unit answers
- [`responses.rs`](src/tests/responses.rs#L17 "answers") (6 tests): device answers other than OK, and a request the device never returns

## Run it

```sh
cargo test --manifest-path userland/virtio_scsi_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 28 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- The device is a model of QEMU behaviour; no test here runs under a hypervisor.
- The driver sets up only the request queue, so the control and event queues (task management, hotplug events) are neither driven nor modelled.
- Units are the `nonos_scsi` simulated ones; no real disk contents are read.
