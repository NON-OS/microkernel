# partition_table_proofs

Host proofs for the GPT reader of the kernel block layer: which table a disk names, from its first two sectors, its last and the arrays they point at ([`choose.rs:33`](../../src/hardware/block_device/gpt/choose.rs#L33 "choose")), where NONOS keeps its store, plan and data on it ([`layout.rs:49`](../../src/hardware/block_device/gpt/layout.rs#L49 "layout")), and where its tools partition lies ([`src/hardware/block_device/gpt/tools.rs:31`](../../src/hardware/block_device/gpt/tools.rs#L31 "tools")). Every file of `src/hardware/block_device/gpt` is mounted by `#[path]` as shipped, but the one that reads the disk ([`src/hardware/block_device/gpt/read.rs:40`](../../src/hardware/block_device/gpt/read.rs#L40 "table")) and two lookups the reader does not use. The disk is an image in memory, and one check holds every result to the same properties ([`check.rs:38`](src/check.rs#L38 "table")): a believed table names partitions inside the disk that share no sector ([`check.rs:53`](src/check.rs#L53 "assert")), and the NONOS places it gives lie on the disk ([`check.rs:60`](src/check.rs#L60 "assert")). The fuzz target of [`fuzz`](fuzz/README.md) runs the same check. No other crate depends on it.

## What it proves

| Property | Test |
|---|---|
| A whole table is read from the primary, with or without a backup | [`table.rs:36`](src/tests/table.rs#L36 "a_whole_table_is_read_from_the_primary") |
| A damaged primary falls to the backup | [`table.rs:42`](src/tests/table.rs#L42 "a_damaged_primary_falls_to_the_backup") |
| Headers that disagree keep the primary and say so | [`table.rs:49`](src/tests/table.rs#L49 "headers_that_disagree_keep_the_primary_and_say_so") |
| A damaged array with no backup names nothing | [`table.rs:58`](src/tests/table.rs#L58 "a_damaged_array_with_no_backup_names_nothing") |
| Two partitions that share a sector name nothing | [`table.rs:65`](src/tests/table.rs#L65 "overlapping_partitions_name_nothing") |
| A partition outside the usable range is left out | [`table.rs:71`](src/tests/table.rs#L71 "a_partition_outside_the_usable_range_is_left_out") |
| Without a protective MBR a signature is not believed, and a blank disk has no GPT | [`table.rs:80`](src/tests/table.rs#L80 "without_a_protective_mbr_a_signature_is_not_believed") |
| An MBR record that starts anywhere but LBA 1 protects nothing | [`table.rs:89`](src/tests/table.rs#L89 "an_mbr_that_protects_from_another_lba_protects_nothing") |
| The table places the store, plan and data from their partitions | [`layout.rs:33`](src/tests/layout.rs#L33 "the_table_places_the_store_plan_and_data") |
| Two stores, or a plan of one sector, place nothing from the table | [`layout.rs:45`](src/tests/layout.rs#L45 "two_stores_or_a_one_sector_plan_place_nothing_from_the_table") |
| Another system over the fixed sectors crosses them | [`layout.rs:53`](src/tests/layout.rs#L53 "another_system_over_the_fixed_sectors_crosses") |
| The table holds a partition by its unique id | [`layout.rs:58`](src/tests/layout.rs#L58 "the_table_holds_a_partition_by_its_unique_id") |
| The one tools partition gives its extent | [`tools.rs:33`](src/tests/tools.rs#L33 "the_one_tools_partition_gives_its_extent") |
| A table without a tools partition, or with two, gives none | [`tools.rs:44`](src/tests/tools.rs#L44 "two_tools_partitions_give_none") |
| The tools type is a version 4 GUID apart from the store and plan | [`tools.rs:55`](src/tests/tools.rs#L55 "the_tools_type_is_its_own") |
| A tools partition over the fixed sectors, with no store or plan of its own, crosses them | [`tools.rs:63`](src/tests/tools.rs#L63 "a_tools_partition_over_the_fixed_sectors_crosses_them") |
| Random disks of 0 to 63 sectors, raw and resealed, never break the reader | [`random.rs:27`](src/tests/random.rs#L27 "random_disks_never_break_the_reader") |

## Limits

- Disks here have 512-byte sectors and at most 4096 of them; the reader takes no other sector size.
- The CRC is the mounted `crc32.rs`, so these tests hold the reader to itself, not to another implementation of CRC-32.
- The loader partition lookup (`boot.rs`) and the store and plan offsets (`window.rs`) are not mounted.

## Run it

```sh
cargo test --manifest-path userland/partition_table_proofs/Cargo.toml
cargo clippy --manifest-path userland/partition_table_proofs/Cargo.toml --all-targets -- -D warnings
```
