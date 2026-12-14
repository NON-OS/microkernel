# nonos_smbios_proofs

`nonos_smbios_proofs` holds [nonos_smbios](../nonos_smbios/README.md) to DSP0134 on the host, with the crate sources mounted by path ([`lib.rs:17`](src/lib.rs#L17 "nonos_smbios")), and mounts the kernel own SMBIOS entry check and copy decision as the kernel builds them, so both are held to one rule ([`kernel.rs:20`](src/kernel.rs#L20 "smbios_copy")). Tables are built byte by byte as DSP0134 lays them out, including the machine QEMU `-machine q35` describes ([`build.rs:17`](src/build.rs#L17 "DSP0134")).

## What it proves

| Test | Property | Cite |
|---|---|---|
| `sm3_and_sm` | both entry point forms, their sums and fields | [`entry_tests.rs:27`](src/tests/entry_tests.rs#L27 "sm3_and_sm") |
| `qemu_names_its_machine` | the QEMU table gives its maker, product and chassis | [`walk_tests.rs:26`](src/tests/walk_tests.rs#L26 "qemu_names_its_machine") |
| `broken_tables_end_the_walk_where_they_break` | a broken structure stops the walk there | [`walk_tests.rs:40`](src/tests/walk_tests.rs#L40 "broken_tables_end_the_walk_where_they_break") |
| `strings_by_index_and_text_made_safe` | string indices from 1; shown text is safe | [`walk_tests.rs:55`](src/tests/walk_tests.rs#L55 "strings_by_index_and_text_made_safe") |
| `entry_points_parse_only_as_their_bytes_say` | F-105: seeded honest and lying entry points; whatever parses sums to zero and lies inside the bytes | [`seeded_entry_tests.rs:28`](src/tests/seeded_entry_tests.rs#L28 "entry_points_parse_only_as_their_bytes_say") |
| `honest_structures_before_a_lie_are_found_and_nothing_past_the_table_is_read` | F-105: every honest structure before a lie is found, nothing after it, no slice outside the table | [`seeded_walk_tests.rs:35`](src/tests/seeded_walk_tests.rs#L35 "honest_structures_before_a_lie_are_found_and_nothing_past_the_table_is_read") |
| `the_kernel_copies_only_what_the_library_reads` | F-105b: whenever the kernel copies a table, the library accepts the copy and reads no byte past it | [`seeded_kernel_tests.rs:30`](src/tests/seeded_kernel_tests.rs#L30 "the_kernel_copies_only_what_the_library_reads") |
| `every_field_must_match`, `blank_and_empty_match_nothing`, `the_device_must_be_the_one_named` | quirk matching | [`quirk_tests.rs:47`](src/tests/quirk_tests.rs#L47 "every_field_must_match") |
| `the_shipping_table_passes_and_is_empty`, `every_rule_is_checked` | the shipped quirk table passes its rules; each broken rule is caught | [`quirk_table_tests.rs:37`](src/tests/quirk_table_tests.rs#L37 "the_shipping_table_passes_and_is_empty") |

The fuzz target runs any bytes as entry point and table: no panic, the kernel copies at most `ENTRY_MAX` and a table span that is never empty, over `TABLE_MAX`, or wrapping ([`smbios.rs:17`](fuzz/fuzz_targets/smbios.rs#L17 "SMBIOS")).

## Run it

```
cargo test --manifest-path userland/nonos_smbios_proofs/Cargo.toml
```

Run here on 2026-12-14: 12 tests passed, 0 failed. The fuzz target was not run here.

## Limits

- Seeded sweeps cover the seeds the tests draw, not every table.
- Real firmware tables are not in the tree; the only machine table is the QEMU one built here.
