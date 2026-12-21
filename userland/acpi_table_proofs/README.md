# acpi_table_proofs

Host proofs for the ACPI table decoders of the kernel, each of which reads a firmware table from its bytes and no pointer: the MADT walk ([`walk.rs:29`](../../src/arch/x86_64/acpi/parser/madt/walk.rs#L29 "structures")), MCFG ([`mcfg_decode.rs:40`](../../src/arch/x86_64/acpi/parser/other/mcfg_decode.rs#L40 "windows")), HPET ([`hpet_decode.rs:30`](../../src/arch/x86_64/acpi/parser/other/hpet_decode.rs#L30 "hpet_base")), SLIT ([`slit_matrix.rs:34`](../../src/arch/x86_64/acpi/parser/other/slit_matrix.rs#L34 "matrix")), SRAT ([`srat_entry.rs:64`](../../src/arch/x86_64/acpi/parser/other/srat_entry.rs#L64 "entries")), LPIT ([`lpit_entry.rs:52`](../../src/arch/x86_64/acpi/parser/other/lpit_entry.rs#L52 "states")), HMAT ([`hmat_entry.rs:58`](../../src/arch/x86_64/acpi/parser/other/hmat_entry.rs#L58 "structures")), WDAT ([`wdat_entry.rs:55`](../../src/arch/x86_64/acpi/parser/other/wdat_entry.rs#L55 "wdat")) and FADT ([`fadt_decode.rs:192`](../../src/arch/x86_64/acpi/hw/fadt_decode.rs#L192 "decode_fadt")). They are mounted by `#[path]` as shipped at the kernel path; the loaders that map a table, the MADT record decoders that fill the kernel registry, and the DMAR and IVRS readers are not. One check per table holds what each returns to what the table may say, the MCFG windows, the SRAT entries, the LPIT states, the WDAT instructions and the HMAT structures to an independent walk of their table, the FADT to the same answer whatever lies past its declared length, and the HPET base to its address field ([`check.rs:40`](src/check.rs#L40 "madt"), [`check.rs:116`](src/check.rs#L116 "all")), and the fuzz target of [`fuzz`](fuzz/README.md) runs every check on each input. No other crate depends on it.

## What it proves

| Property | Test |
|---|---|
| The MADT walk reads each structure by its length | [`madt_mcfg.rs:26`](src/tests/madt_mcfg.rs#L26 "the_madt_walk_reads_each_structure_by_its_length") |
| It stops at a structure that runs past the table or is shorter than two bytes | [`madt_mcfg.rs:37`](src/tests/madt_mcfg.rs#L37 "the_madt_walk_stops_at_a_structure_past_the_table_or_too_short") |
| It believes the declared length, not the bytes handed over | [`madt_mcfg.rs:47`](src/tests/madt_mcfg.rs#L47 "the_madt_walk_believes_the_declared_length_not_the_bytes") |
| MCFG keeps each window and skips a zero base or an inverted bus range | [`madt_mcfg.rs:64`](src/tests/madt_mcfg.rs#L64 "mcfg_keeps_each_window_and_skips_a_zero_base_or_inverted_range") |
| MCFG reads no window past its declared length | [`madt_mcfg.rs:76`](src/tests/madt_mcfg.rs#L76 "mcfg_reads_no_window_past_its_declared_length") |
| SLIT reads a square matrix with 10 on its diagonal | [`numa.rs:34`](src/tests/numa.rs#L34 "slit_reads_a_square_matrix_with_ten_on_its_diagonal") |
| SLIT refuses a short matrix, a bad diagonal, a reserved distance or no locality | [`numa.rs:41`](src/tests/numa.rs#L41 "slit_refuses_a_short_matrix_a_bad_diagonal_or_a_reserved_distance") |
| SLIT refuses a distance of 10 between two localities | [`numa.rs:49`](src/tests/numa.rs#L49 "slit_refuses_a_distance_of_ten_between_two_localities") |
| SRAT keeps an enabled memory affinity and skips a disabled one | [`numa.rs:64`](src/tests/numa.rs#L64 "srat_keeps_an_enabled_memory_affinity_and_skips_a_disabled_one") |
| HMAT reads one entry for each initiator and target pair | [`numa.rs:79`](src/tests/numa.rs#L79 "hmat_reads_one_entry_for_each_initiator_and_target_pair") |
| HMAT keeps the initiator of an attribute only when it is valid | [`numa.rs:100`](src/tests/numa.rs#L100 "hmat_keeps_the_initiator_of_an_attribute_only_when_it_is_valid") |
| HPET reads a block in memory and refuses any other space, no base or a short table | [`power.rs:34`](src/tests/power.rs#L34 "hpet_reads_a_block_in_memory_and_refuses_any_other_space") |
| LPIT reads each native state and its counter | [`power.rs:55`](src/tests/power.rs#L55 "lpit_reads_each_native_state_and_its_counter") |
| LPIT passes over a structure of another type | [`power.rs:67`](src/tests/power.rs#L67 "lpit_passes_over_a_structure_of_another_type") |
| LPIT stops at a state past the table | [`power.rs:78`](src/tests/power.rs#L78 "lpit_stops_at_a_state_past_the_table") |
| WDAT counts an unknown kind or space as malformed | [`power.rs:100`](src/tests/power.rs#L100 "wdat_counts_an_unknown_kind_or_space_as_malformed") |
| WDAT reads no more than it counts or holds, and needs its header | [`power.rs:108`](src/tests/power.rs#L108 "wdat_reads_no_more_than_it_counts_or_holds_and_needs_its_header") |
| A whole FADT gives the fields at their offsets | [`fadt.rs:38`](src/tests/fadt.rs#L38 "a_whole_fadt_gives_the_fields_at_their_offsets") |
| A short FADT reads nothing past its length | [`fadt.rs:47`](src/tests/fadt.rs#L47 "a_short_fadt_reads_nothing_past_its_length") |
| Random bytes, as every table at once, never break a decoder | [`random.rs:25`](src/tests/random.rs#L25 "random_tables_never_break_a_decoder") |

## Limits

- No checksum is read: the decoders take a table the loader already checked.
- The tables are built by hand from the layouts the decoder comments give; where those comments say they were recalled rather than read, these tests hold the decoder to the same recollection.
- A distance of 10 between two localities is refused, as the decoder does; whether firmware may write one is not settled here.

## Run it

```sh
cargo test --manifest-path userland/acpi_table_proofs/Cargo.toml
cargo clippy --manifest-path userland/acpi_table_proofs/Cargo.toml --all-targets -- -D warnings
```
