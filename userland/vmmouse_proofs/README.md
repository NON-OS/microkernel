# vmmouse_proofs

Host proofs for the VMware absolute pointer driver ([capsule_driver_vmmouse](../capsule_driver_vmmouse/README.md)). Every driver file is the shipping source, mounted by path; only the libc under them is the [shim](libc_shim/README.md), whose backdoor call passes the kernel allowlist of backdoor calls, mounted from kernel source, before it reaches a model of the QEMU vmmouse ([`lib.rs`](src/lib.rs#L17 "absolute")). The model answers the version call and the pointer command, status and data calls with the QEMU checks, fed by the host mouse while the guest asks for absolute positions ([`model.rs`](src/model.rs#L17 "vmmouse")). It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/capsule_driver_vmmouse` (7 files) | [`lib.rs:22`](src/lib.rs#L22 "backdoor"), [`lib.rs:24`](src/lib.rs#L24 "constants"), [`userland/vmmouse_proofs/src/lib.rs:32`](src/lib.rs#L32 "packet") and 4 more |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "absolute") | Mounts the driver files and declares the model and tests |
| [`model.rs`](src/model.rs#L17 "vmmouse") | The QEMU vmmouse behind vmport, with the host mouse feeding its queue |
| [`util.rs`](src/tests/util.rs#L17 "backdoor") | A host with a backdoor, and the driver up on it |

## What it proves

- [`bring_up.rs`](src/tests/bring_up.rs#L17 "version") (9 tests): the version, the order of the bring-up calls, and every host on which there is no pointer
- [`serve.rs`](src/tests/serve.rs#L17 "Positions") (11 tests): positions, buttons, wheel and motion posted from the queue, the bound on one look, a pointer lost and brought back, and the console lines

## Run it

```sh
cargo test --manifest-path userland/vmmouse_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 20 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- The host is a model of QEMU; no test here runs under VMware or QEMU.
- The allowlist is the kernel rule as mounted; the kernel path that executes the backdoor instruction is not run.
