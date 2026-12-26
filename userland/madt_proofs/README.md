# madt_proofs

Host proofs for the MADT parser of the kernel ([`src/arch/x86_64/acpi/parser/madt/parse.rs:31`](../../src/arch/x86_64/acpi/parser/madt/parse.rs#L31 "parse_madt")), the code that reads the processors, IO-APICs, interrupt overrides and NMI lines from firmware bytes into the table registry. The parser, its walk, its records and everything they name are mounted by `#[path]` as shipped at the kernel path. Three parts are stand-ins: the direct map, which hands back the address of a buffer ([`phys.rs:20`](src/arch/x86_64/acpi/parser/phys.rs#L20 "directmap")), the broker table check, whose answer the parser only logs ([`acpi.rs:21`](src/hardware/broker/acpi.rs#L21 "verify_table")), and the log. One check copies a table into a buffer, cuts its declared length to the bytes held, runs the parser and holds the processors to the rules the kernel follows, read afresh from the entries, the IO-APICs, overrides and NMI lines to an independent walk of the structures, and the local APIC address and legacy PICs to the header or the last address override ([`check.rs:36`](src/check.rs#L36 "madt")); the fuzz target of [`fuzz`](fuzz/README.md) runs the same check. No other crate depends on it.

## What it proves

| Property | Test |
|---|---|
| Enabled processors are recorded once each | [`processors.rs:31`](src/tests/processors.rs#L31 "enabled_processors_are_recorded_once_each") |
| An online-capable processor counts from MADT revision 5 | [`processors.rs:37`](src/tests/processors.rs#L37 "an_online_capable_processor_counts_from_revision_five") |
| The reserved APIC ids are left out | [`processors.rs:44`](src/tests/processors.rs#L44 "the_reserved_ids_are_left_out") |
| x2APIC copies of xAPIC processors are left out, and kept when there are none | [`processors.rs:54`](src/tests/processors.rs#L54 "x2apic_copies_of_xapic_processors_are_left_out") |
| A structure shorter than its record is skipped | [`processors.rs:63`](src/tests/processors.rs#L63 "a_structure_shorter_than_its_record_is_skipped") |
| An x2APIC processor from id 255 is kept beside xAPIC ones | [`processors.rs:69`](src/tests/processors.rs#L69 "an_x2apic_processor_from_id_255_is_kept_beside_xapic_ones") |
| IO-APICs, overrides and NMI lines are recorded as written | [`routing.rs:24`](src/tests/routing.rs#L24 "ioapics_overrides_and_nmis_are_recorded_as_written") |
| The local APIC address and the legacy PICs come from the header | [`routing.rs:38`](src/tests/routing.rs#L38 "the_local_apic_address_and_legacy_pics_come_from_the_header") |
| A local APIC address override replaces the address | [`routing.rs:45`](src/tests/routing.rs#L45 "a_local_apic_override_replaces_the_address") |
| NMI lines name one processor, by xAPIC or x2APIC uid, or all of them | [`routing.rs:51`](src/tests/routing.rs#L51 "nmi_lines_name_one_processor_or_all") |
| Routing structures too short for their record, or of other types, are passed over | [`routing.rs:63`](src/tests/routing.rs#L63 "routing_structures_too_short_or_of_other_types_are_passed_over") |
| Random tables never break the parser, and no APIC id is recorded twice | [`random.rs:25`](src/tests/random.rs#L25 "random_tables_never_break_the_parser"), [`check.rs:49`](src/check.rs#L49 "an APIC id recorded twice") |

## Limits

- The declared length is cut to the bytes held, so a header that claims more than its table holds is not run here; on the machine that read is bounded by the table limit of the parser.
- The checksum is not checked: the kernel logs a bad one and keeps the table, and the stand-in says every table holds.

## Run it

```sh
cargo test --manifest-path userland/madt_proofs/Cargo.toml
cargo clippy --manifest-path userland/madt_proofs/Cargo.toml --all-targets -- -D warnings
```
