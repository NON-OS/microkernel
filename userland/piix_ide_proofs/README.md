# piix_ide_proofs

`piix_ide_proofs` runs the shipping source of the PIIX IDE disk driver (`capsule_driver_piix_ide`, every file mounted by `#[path]`) on the host against a model of the PIIX bus master function and the ATA drives on its two channels ([`lib.rs:17`](src/lib.rs#L17 "PIIX")). Only the broker under the driver is replaced, by [libc_shim](libc_shim/README.md), with port I/O answered by the model and the DMA grant on host memory. The kernel listing of compatibility-mode channels is mounted too and tested alongside (`src/hardware`). It is used by no other crate.

## What it proves

| File | Tests | Property |
|---|---|---|
| [`bring_up.rs`](src/tests/bring_up.rs#L17 "claim") | 9 | broker calls in order from claim to disks found; channel resets with the interrupt held down; every slot probed |
| [`refusals.rs`](src/tests/refusals.rs#L17 "refuses") | 9 | a bring-up step the broker refuses gives back everything taken before it |
| [`wire.rs`](src/tests/wire.rs#L17 "wire") | 10 | the block wire: who may reach the medium, units, GEOMETRY, IDENTIFY, FLUSH, every malformed request |
| [`io.rs`](src/tests/io.rs#L17 "READ") | 7 | READ and WRITE through the engine: the command the disk sees, the descriptor table, the sectors that move |
| [`identity.rs`](src/tests/identity.rs#L17 "IDENTIFY") | 6 | IDENTIFY DEVICE read for what the driver needs |
| [`faults.rs`](src/tests/faults.rs#L17 "error") | 6 | a disk that reports an error, and one that never finishes |
| [`pure.rs`](src/tests/pure.rs#L17 "pure") | 9 | descriptor table, task file, request range, discovery, compatibility-mode channel listing |
| [`fixed_flags_tests.rs`](src/hardware/broker/fixed_flags_tests.rs#L17 "compatibility") | 1 | a compatibility channel window carries the fixed-window flag and none of a BAR flags |

The model in [`src/model/`](src/model/mod.rs#L17 "model") answers each port access as ATA, the 82371AB data sheet and QEMU piix do ([`mod.rs:19`](src/model/mod.rs#L19 "QEMU")); [`server.rs`](src/server.rs#L17 "server") mounts the driver server files with the request path public.

## Run it

```
cargo test --manifest-path userland/piix_ide_proofs/Cargo.toml
```

Run here on 2026-12-14: 57 tests passed, 0 failed.

## Limits

- The model is written for these tests; no PIIX hardware or QEMU run is part of this crate.
- Only what the driver uses of ATA is modelled.
