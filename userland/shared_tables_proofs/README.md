# shared_tables_proofs

Host proofs for the SPCR and PCCT parsers of the kernel ([`spcr.rs:50`](../../src/arch/aarch64/acpi/spcr.rs#L50 "spcr"), [`pcct.rs:40`](../../src/arch/aarch64/acpi/pcct.rs#L40 "pcct")), which an Arm machine and a PC server share: the PC loaders read both at boot through them ([`src/arch/x86_64/acpi/parser/other/parse_all.rs:38`](../../src/arch/x86_64/acpi/parser/other/parse_all.rs#L38 "parse_serial_console")). The parsers, the header check and the field readers they use are mounted by `#[path]` as shipped at the kernel path; the loaders that map a table are not. One check per table parses the bytes and holds what comes back to the table, the base and length of each PCCT subspace included ([`spcr.rs:31`](src/check/spcr.rs#L31 "spcr"), [`pcct.rs:40`](src/check/pcct.rs#L40 "pcct")), and a third hands them any bytes as given and sealed as each table, so the parsers read past their header check ([`seal.rs:41`](src/check/seal.rs#L41 "all")); the fuzz target of [`fuzz`](fuzz/README.md) runs it. No other crate depends on it.

## What it proves

| Property | Test |
|---|---|
| An SPCR of each revision is read field by field from its own offsets | [`spcr.rs:25`](src/tests/spcr.rs#L25 "every_revision_holds_to_its_table") |
| An SPCR cut short, with a bad sum or another signature is not read | [`spcr.rs:34`](src/tests/spcr.rs#L34 "a_table_cut_unsealed_or_misnamed_is_not_read") |
| The namespace path stops at its terminator | [`spcr.rs:46`](src/tests/spcr.rs#L46 "a_namespace_path_stops_at_its_terminator") |
| A namespace path outside the table tail is not read | [`spcr.rs:52`](src/tests/spcr.rs#L52 "a_namespace_path_outside_the_table_tail_is_not_read") |
| A PCI port and its interface type come from their offsets | [`spcr.rs:64`](src/tests/spcr.rs#L64 "a_pci_port_and_its_interface_come_from_their_offsets") |
| PCCT subspaces of every type keep their place and their type | [`pcct.rs:26`](src/tests/pcct.rs#L26 "subspaces_of_every_type_keep_their_place") |
| A subspace shorter than its type keeps its place unread | [`pcct.rs:37`](src/tests/pcct.rs#L37 "a_subspace_shorter_than_its_type_keeps_its_place_unread") |
| A PCCT its subspaces do not tile is not read | [`pcct.rs:44`](src/tests/pcct.rs#L44 "a_table_its_subspaces_do_not_tile_is_not_read") |
| No more subspaces are read than there are identifiers | [`pcct.rs:52`](src/tests/pcct.rs#L52 "no_more_subspaces_are_read_than_there_are_identifiers") |
| Each subspace reads its shared memory base and length at the offsets of its type | [`pcct.rs:58`](src/tests/pcct.rs#L58 "each_subspace_window_comes_from_the_offsets_of_its_type") |
| Random tables never break a parser | [`random.rs:25`](src/tests/random.rs#L25 "random_tables_never_break_a_parser") |

## Limits

- The checks compare each field with the bytes at its offset; whether those offsets are the ones the specifications give is not checked here, as the parser comments say.
- The SDEV parser of the same tree is not mounted.

## Run it

```sh
cargo test --manifest-path userland/shared_tables_proofs/Cargo.toml
cargo clippy --manifest-path userland/shared_tables_proofs/Cargo.toml --all-targets -- -D warnings
```
