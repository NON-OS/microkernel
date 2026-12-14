# vmbus_proofs

Host proofs for the VMBus core capsule ([capsule_driver_vmbus](../capsule_driver_vmbus/README.md)). Every driver file is the shipping source, mounted by path; only the libc under them is the [shim](libc_shim/README.md), whose SynIC calls pass the kernel check of what the core may post, also mounted from kernel source, before they reach a model of a VMBus host ([`lib.rs`](src/lib.rs#L17 "shipping")). The host model answers as QEMU `hw/hyperv/vmbus.c` does, and a message a guest should not send fails the test ([`model.rs`](src/model.rs#L17 "answers")). It is a test crate only.

## What it holds

The shipping source runs here unchanged, mounted with `#[path]`:

| Shipping source | Mounted at |
|---|---|
| `userland/capsule_driver_vmbus` (12 files) | [`lib.rs:22`](src/lib.rs#L22 "connect"), [`lib.rs:24`](src/lib.rs#L24 "constants"), [`lib.rs:26`](src/lib.rs#L26 "discover") and 9 more |

The crate adds its own model and tests:

| File | What it is |
|---|---|
| [`lib.rs`](src/lib.rs#L17 "shipping") | Mounts the driver files and declares the model and tests |
| [`model.rs`](src/model.rs#L17 "answers") | The VMBus host: contact checked, version taken or refused, offers and their end, withdrawals, released relids and unload |
| [`util.rs`](src/tests/util.rs#L17 "channels") | The VMBus root, a host with channels, and the core up on it |

## What it proves

- [`bring_up.rs`](src/tests/bring_up.rs#L17 "contact") (8 tests): the claim, the grant and what the contact names, and every failure giving back what was taken
- [`connect.rs`](src/tests/connect.rs#L17 "versions") (5 tests): versions are tried newest first, the contact takes its pre-5.0 or 5.0 form, and the connection the host names is used
- [`serve.rs`](src/tests/serve.rs#L17 "withdrawn") (15 tests): offers added and withdrawn, the bound on one look and on the table, the console, and host messages read only as far as they reach
- [`give_back.rs`](src/tests/give_back.rs#L17 "Nothing") (2 tests): an offer the full table cannot keep gets no record, and a host naming a connection the kernel refuses is told to forget the contact
- [`wire.rs`](src/tests/wire.rs#L17 "protocol") (2 tests): channel message numbers are pinned to the QEMU protocol header, the same values as the Linux enum, not taken from the core

## Run it

```sh
cargo test --manifest-path userland/vmbus_proofs/Cargo.toml
```

Run here on 2026-12-14 with `--offline` and a scratch `CARGO_TARGET_DIR`: 32 tests passed, none failed.
The nightly [ci-proofs-all](../../.github/workflows/ci-proofs-all.yml#L33 "nonos-proofs-all") run tests it with every other crate whose directory ends in `_proofs` ([discover.py](../../tools/nonos_proofs_affected/discover.py#L32 "_proofs")).

## Limits

- The host is a model of QEMU behaviour; no test here runs under Hyper-V or QEMU.
- Devices on the bus are proved in their own crates, such as [storvsc_proofs](../storvsc_proofs/README.md).
- Interrupt delivery through the SynIC is not modelled beyond the post and message calls the shim serves.
