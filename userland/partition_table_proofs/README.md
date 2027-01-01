# partition_table_proofs

Host proofs for the GPT reader of the kernel block layer: which table a disk names, from its first two sectors, its last and the arrays they point at ([`choose.rs:33`](../../src/hardware/block_device/gpt/choose.rs#L33 "choose")), where NONOS keeps its store, plan and data on it ([`layout.rs:49`](../../src/hardware/block_device/gpt/layout.rs#L49 "layout")), and where its tools partition lies ([`src/hardware/block_device/gpt/tools.rs:31`](../../src/hardware/block_device/gpt/tools.rs#L31 "tools")). Every file of `src/hardware/block_device/gpt` but [`window.rs`](../../src/hardware/block_device/gpt/window.rs) is mounted by `#[path]` as shipped, and so is [`identify.rs:33`](../../src/hardware/block_device/identify.rs#L33 "identify"), which says whether a disk is the NONOS disk. The disk is an image in memory behind a row of the block layer ([`drive.rs`](src/hardware/block_device/drive.rs)), and one check holds every result to the same properties ([`check.rs:43`](src/check.rs#L43 "table")): a believed table names partitions inside the disk that share no sector, and the NONOS places it gives lie on the disk. The fuzz target of [`fuzz`](fuzz/README.md) runs the same check. No other crate depends on it.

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
| On a disk placed by its table alone, no GPT is no disk | [`by_table.rs:68`](src/tests/by_table.rs#L68 "no_gpt_is_no_disk") |
| There, two damaged headers are no disk | [`by_table.rs:73`](src/tests/by_table.rs#L73 "both_headers_failed_is_no_disk") |
| There, a table without NONOS partitions is no disk | [`by_table.rs:85`](src/tests/by_table.rs#L85 "no_nonos_partitions_is_no_disk") |
| There, anything but one store, one plan and one data partition is no disk | [`by_table.rs:91`](src/tests/by_table.rs#L91 "anything_but_one_of_each_is_no_disk") |
| There, a table in sectors beside one in blocks is no disk | [`by_table.rs:139`](src/tests/by_table.rs#L139 "a_table_in_sectors_beside_one_in_blocks_is_no_disk") |
| Only the internal SSD of Apple silicon is such a disk | [`by_table.rs:166`](src/tests/by_table.rs#L166 "only_the_internal_ssd_of_apple_silicon_is_placed_by_its_table_alone") |
| The same disks are found, or refused, through the driver of the SSD controller on its model | [`by_table_ans.rs:100`](src/tests/by_table_ans.rs#L100 "a_disk_is_the_same_through_the_controller") |
| There, a block that cannot be read is never taken for a table | [`by_table_ans.rs:121`](src/tests/by_table_ans.rs#L121 "a_bad_block_in_the_way_is_never_taken_for_a_table") |
| There, an SSD that is lost at any read is no disk | [`by_table_ans.rs:138`](src/tests/by_table_ans.rs#L138 "an_ssd_lost_on_the_way_is_no_disk") |
| A write lands inside the store, the plan or the data partition, or is refused | [`write.rs:51`](src/tests/write.rs#L51 "every_sector_outside_the_three_partitions_is_refused") |
| A write whose end is past 64 bits is refused | [`write.rs:69`](src/tests/write.rs#L69 "a_write_whose_end_is_past_64_bits_is_refused") |
| A table changed after the disk was kept opens nothing | [`write.rs:82`](src/tests/write.rs#L82 "a_table_changed_after_the_disk_was_kept_opens_nothing") |
| A disk with another system is only read until the boot came from it | [`write.rs:94`](src/tests/write.rs#L94 "a_disk_with_another_system_is_only_read_until_the_boot_came_from_it") |
| Random disks of 0 to 63 sectors, raw and resealed, never break the reader | [`random.rs:27`](src/tests/random.rs#L27 "random_disks_never_break_the_reader") |

## Limits

- Disks here are addressed in 512-byte sectors, at most 8192 of them, with tables laid in blocks of 512 to 4096 bytes.
- The CRC is the mounted `crc32.rs`, so these tests hold the reader to itself, not to another implementation of CRC-32.
- The store and plan offsets (`window.rs`) are not mounted.
- No table here was copied from a real SSD; each is built by the tests.

## Run it

```sh
cargo test --manifest-path userland/partition_table_proofs/Cargo.toml
cargo clippy --manifest-path userland/partition_table_proofs/Cargo.toml --all-targets -- -D warnings
```
