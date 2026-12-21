# arm_tables_proofs

Host proofs for the Arm table parsers of the kernel: DBG2 ([`dbg2.rs:33`](../../src/arch/aarch64/acpi/dbg2.rs#L33 "dbg2")), GTDT ([`timers.rs:49`](../../src/arch/aarch64/acpi/gtdt/timers.rs#L49 "gtdt")), PPTT ([`walk.rs:34`](../../src/arch/aarch64/acpi/pptt/walk.rs#L34 "pptt")) and the GIC structures of the MADT ([`walk.rs:40`](../../src/arch/aarch64/acpi/madt/walk.rs#L40 "madt_gic")). The parsers, the header check and the field readers they use are mounted by `#[path]` as shipped at the kernel path, with the SPCR parser whose register reader DBG2 shares; the loaders that map a table are not. One check per table parses the bytes and holds what comes back to the table, the GTDT blocks and watchdogs to an independent walk ([`dbg2.rs:31`](src/check/dbg2.rs#L31 "dbg2"), [`gtdt.rs:59`](src/check/gtdt.rs#L59 "gtdt"), [`pptt.rs:24`](src/check/pptt.rs#L24 "pptt"), [`madt.rs:24`](src/check/madt.rs#L24 "madt")), and one more hands them any bytes as given and sealed as each table, so the parsers read past their header check ([`seal.rs:52`](src/check/seal.rs#L52 "all")); the fuzz target of [`fuzz`](fuzz/README.md) runs it. No other crate depends on it.

## What it proves

| Property | Test |
|---|---|
| The DBG2 devices a table counts are read inside it | [`dbg2.rs:28`](src/tests/dbg2.rs#L28 "the_devices_counted_are_read_inside_the_table") |
| A DBG2 device past the table, or a path in its header, refuses the table | [`dbg2.rs:36`](src/tests/dbg2.rs#L36 "a_device_past_the_table_or_a_path_in_its_header_is_refused") |
| No more DBG2 devices are kept than the cap | [`dbg2.rs:44`](src/tests/dbg2.rs#L44 "no_more_devices_are_kept_than_the_cap") |
| Each DBG2 register keeps its address and size | [`dbg2.rs:51`](src/tests/dbg2.rs#L51 "each_register_keeps_its_address_and_size") |
| A GTDT of each revision reads its fixed part and its watchdog | [`gtdt.rs:25`](src/tests/gtdt.rs#L25 "each_revision_reads_its_fixed_part_and_watchdog") |
| A GTDT shorter than its revision is not read | [`gtdt.rs:34`](src/tests/gtdt.rs#L34 "a_table_shorter_than_its_revision_is_not_read") |
| A GT block keeps each frame at its offset | [`gtdt.rs:41`](src/tests/gtdt.rs#L41 "a_gt_block_keeps_each_frame_at_its_offset") |
| GICCs are kept in order past other types | [`madt.rs:24`](src/tests/madt.rs#L24 "giccs_are_kept_in_order_past_other_types") |
| A GICC shorter than its type refuses the table | [`madt.rs:31`](src/tests/madt.rs#L31 "a_gicc_shorter_than_its_type_refuses_the_table") |
| Each GIC part is kept by its type | [`madt.rs:36`](src/tests/madt.rs#L36 "each_gic_part_is_kept_by_its_type") |
| A PPTT package of two cores is read with every reference whole | [`pptt.rs:36`](src/tests/pptt.rs#L36 "a_package_of_two_cores_is_read_whole") |
| A PPTT parent that loops or names nothing refuses the table | [`pptt.rs:43`](src/tests/pptt.rs#L43 "a_parent_that_loops_or_names_nothing_is_refused") |
| Random tables never break a parser | [`random.rs:25`](src/tests/random.rs#L25 "random_tables_never_break_a_parser") |

## Limits

- The checks compare fields with the bytes at their offsets; whether those offsets are the ones the specifications give is not checked here, as the parser comments say.
- The IORT and SDEV parsers of the same tree are not mounted, and the SPCR parser is only run, not checked; its checks are in [shared_tables_proofs](../shared_tables_proofs/README.md).

## Run it

```sh
cargo test --manifest-path userland/arm_tables_proofs/Cargo.toml
cargo clippy --manifest-path userland/arm_tables_proofs/Cargo.toml --all-targets -- -D warnings
```
