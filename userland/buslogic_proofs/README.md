# buslogic_proofs

Host proofs for the BusLogic MultiMaster SCSI driver, [`capsule_driver_buslogic`](../capsule_driver_buslogic). The driver files and the shared `nonos_scsi_serve` files are the shipping source, mounted by `#[path]`; only the broker and libc under them are the [stand-in](libc_shim/README.md), with port I/O answered by a model of the adapter ([`src/lib.rs:17`](src/lib.rs#L17 "MultiMaster")). The model answers as VirtualBox DevBusLogic does: four registers and the command protocol, the hard reset, the extended mailboxes, and each CCB run on the simulated logical units of `nonos_scsi` ([`src/model.rs:17`](src/model.rs#L17 "DevBusLogic"), [`Cargo.toml:20`](Cargo.toml#L20 "nonos_scsi")). 19 tests pass.

## What it holds

| Path | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | driver files (adapter, constants, discover, hba, port, wait) and `nonos_scsi_serve` (say, server, units, wire) by path; the service name `driver.buslogic0` ([`lib.rs:51`](src/lib.rs#L51 "NAME")) |
| [`src/setup.rs`](src/setup.rs) | the setup files of the driver by path |
| [`src/model.rs`](src/model.rs) | the MultiMaster adapter model |
| [`src/tests/`](src/tests/mod.rs) | the tests below; `util.rs` builds an adapter and requests |
| [`libc_shim/`](libc_shim/README.md) | the `nonos_libc` stand-in |

## What it proves

| File | Property |
|---|---|
| [`bring_up.rs`](src/tests/bring_up.rs) | claim, ports, a DMA32 grant, then reset and mailboxes, in order; every target but the own id of the adapter is scanned; refusals give back everything taken; a grant above 4 GiB is given back ([`bring_up.rs:78`](src/tests/bring_up.rs#L78 "refusals_give_back_everything_taken")) |
| [`bring_up.rs`](src/tests/bring_up.rs) | each command completion is cleared before the next; an underrun on a short answer is not an error; a disk past 2 TiB needs a 16-byte CDB the CCB cannot carry ([`bring_up.rs:150`](src/tests/bring_up.rs#L150 "a_disk_past_2_tib_needs_a_16_byte_cdb_the_ccb_cannot_carry")) |
| [`io.rs`](src/tests/io.rs) | a read CCB carries its buffer, sense, target and LUN; many requests through one mailbox pair; completions and host statuses; sense residuals ([`io.rs:26`](src/tests/io.rs#L26 "a_read_ccb_carries_its_buffer_sense_target_and_lun")) |
| [`io.rs`](src/tests/io.rs) | a request never completed resets the adapter and the next works once; an adapter that does not come back is given up on ([`io.rs:126`](src/tests/io.rs#L126 "an_adapter_that_does_not_come_back_is_given_up_on")) |

## Run it

```sh
cargo test --manifest-path userland/buslogic_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-buslogic_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 19 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- The adapter is a model of what VirtualBox presents; no physical BusLogic card is exercised.
- Disks past 2 TiB are not reachable: the CCB cannot carry a 16-byte CDB ([`bring_up.rs:150`](src/tests/bring_up.rs#L150 "a_disk_past_2_tib_needs_a_16_byte_cdb_the_ccb_cannot_carry")).
