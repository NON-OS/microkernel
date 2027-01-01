# partition_table_proofs fuzz

cargo-fuzz target for the GPT reader of the kernel block layer, through the check of [partition_table_proofs](../README.md) ([`Cargo.toml:33`](Cargo.toml#L33 "partition_table_proofs")). The first byte of an input says how to read the rest: as a disk image as it is, or given a protective MBR, a primary header with the size, own LBA, usable range and array shape a tool writes, and the CRCs of that header and its array, in blocks of 512 or 4096 bytes, so the fuzzer spends its time on the partition entries.

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`partition_table`](fuzz_targets/partition_table.rs#L50 "disk") | Any disk image: the reader never panics, a table it believes names partitions inside the disk that share no sector, and the NONOS places it gives lie on the disk; where only the table may place NONOS, a kept disk has its store, plan and data named by its table. | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The backup header is not built by the target; a backup the fuzzer forms by chance is read like any other.

## Run it

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins.

```sh
cd userland/partition_table_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run partition_table
```
