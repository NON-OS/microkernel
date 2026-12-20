# nonos_scsi fuzz

A cargo-fuzz target for the command layer in [nonos_scsi](../README.md). virtio-scsi, Fusion-MPT,
PVSCSI, BusLogic and storvsc all share this layer. The target runs it under an adapter whose target
answers anything ([`Cargo.toml:31`](Cargo.toml#L31 "nonos_scsi")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`scsi_probe`](fuzz_targets/scsi_probe.rs#L78 "fuzz_target!(") | A probe and a read end. A disk kept has a block size the layer serves and a printable serial, and a read of it is the length asked. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

The adapter ([`scsi_probe.rs:50`](fuzz_targets/scsi_probe.rs#L50 "impl Hba")) answers each command
from the next input bytes: a fault or a status, sense bytes for CHECK CONDITION, a residual, and the
data of a read. That way the probe meets every reply a target can give, in every order.

- [`probe`](../src/disk.rs#L109 "pub fn probe") sends inquiry, the serial page, test unit ready,
  read capacity (10, then 16) and mode sense. Each command is tried at most `TRIES` times
  ([`scsi_probe.rs:82`](fuzz_targets/scsi_probe.rs#L82 "does not end")).
- A disk the probe keeps has a block size from 512 bytes to 4 KiB and a serial of printable text
  ([`scsi_probe.rs:87`](fuzz_targets/scsi_probe.rs#L87 "not text")).
- [`read`](../src/disk.rs#L218 "pub fn read") of that disk returns exactly the bytes asked, or an
  error.

## Limits

- The target calls one adapter at one address. The drivers own their rings and their buffers,
  and those are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/nonos_scsi/fuzz
cargo +nightly-2026-01-16 fuzz run scsi_probe -- -max_total_time=1800
```
