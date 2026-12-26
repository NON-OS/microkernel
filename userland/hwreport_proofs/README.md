# hwreport_proofs

Host proofs for the hardware report: [`nonos_hwreport`](../nonos_hwreport/README.md)
(the scrubbed report writer and parser), [`hwreport_seal`](../hwreport_seal/README.md)
(the TPM challenge, receipt bundle and send digest), the pure decisions of
[`capsule_hwreport`](../capsule_hwreport/README.md) mounted from its source,
and the kernel boot census rule mounted from `src/hardware/boot_census`
([`Cargo.toml`](Cargo.toml), [`userland/hwreport_proofs/src/lib.rs:82`](src/lib.rs#L82 "path")). The
central property: no MAC, address, UUID, serial, TPM certificate or time
planted in a boot log survives into a report, and every report the writer
makes parses. No other crate depends on it.

## What it holds

| Path | Role |
|---|---|
| [`src/sweep_gen.rs`](src/sweep_gen.rs#L21 "WORDS"), [`src/sweep_tpm_gen.rs`](src/sweep_tpm_gen.rs#L24 "bytes") | random log lines with planted values, and TPM material as DER, PEM and hex |
| [`src/rng.rs`](src/rng.rs#L19 "Rng") | a seeded generator, so every sweep repeats exactly |
| [`src/sample.rs`](src/sample.rs#L22 "NIC") | a small report the parser tests start from |
| [`src/scrub_run.rs`](src/scrub_run.rs#L22 "run") | one line through the scrub |
| `src/*_tests.rs` | the tests, one concern per file |

## What it proves

| Area | Property | Cite |
|---|---|---|
| Scrub | every value shape is masked wherever it sits; a line naming something personal is dropped whole | [redact](src/redact_tests.rs#L22 "every_shape_of_value_is_masked_wherever_it_sits"), [drop](src/redact_drop_tests.rs#L22 "a_line_that_names_something_personal_is_dropped_whole") |
| Sweeps | no planted value survives into a report, beside driver lines too, and every report parses | [sweep](src/sweep_tests.rs#L28 "no_planted_value_survives_into_a_report_and_every_report_parses"), [drivers](src/sweep_driver_tests.rs#L50 "no_planted_value_survives_beside_driver_lines_and_every_report_parses") |
| Time | clock times, dates and boot stamps are masked; the BIOS date is cut to its year | [time](src/time_tests.rs#L23 "times_and_dates_are_masked_wherever_they_sit"), [bios](src/bios_year_tests.rs#L28 "the_bios_date_is_cut_to_its_year") |
| Parser | random bytes and mutated reports never panic; each wrong line is refused by its number | [sweep](src/parse_sweep_tests.rs#L25 "random_bytes_and_mutated_reports_never_panic"), [lines](src/parse_tests.rs#L24 "the_writers_report_parses_with_every_line_counted") |
| Lines | cpu, bench, driver, image and tpm lines write and parse back; single-byte changes are judged | [cpu](src/cpu_bench_tests.rs#L35 "written_lines_parse_back"), [driver](src/driver_tests.rs#L38 "the_writer_says_bound_or_failed_with_one_word"), [tpm](src/tpm_tests.rs#L24 "the_written_line_reads_back_in_the_order_the_words_came") |
| Bench | figures are written rounded to two significant digits, and only a rounded figure parses | [bench](src/bench_precision_tests.rs#L29 "round_keeps_two_significant_digits_and_the_nearest") |
| ACPI | a model table carries its digest; a table that could name one unit does not | [acpi](src/acpi_tests.rs#L37 "model_tables_carry_their_digest") |
| Census | the kernel census rule for a laptop, a desktop and a VM, read back by the report parser and by the About card | [`userland/hwreport_proofs/src/census_tests.rs:116`](src/census_tests.rs#L116 "the_laptop_is_green_with_every_row_up_but_thermal_held"), [about](src/census_about_tests.rs#L46 "about_shows_each_class_and_why_from_the_kernels_lines") |
| Seal | the challenge and send digest match an independent BLAKE3; every bundle byte changes the digest | [seal](src/seal_tests.rs#L26 "the_challenge_matches_an_independent_blake3"), [digest](src/digest_tests.rs#L29 "the_digest_matches_an_independent_blake3") |
| Capsule | argv, boot flags, device records, log reading, report file naming and the `--send` code | [argv](src/capsule_tests.rs#L41 "every_argv_of_up_to_three_words"), [save](src/save_tests.rs#L30 "the_path_is_in_the_home_directory_with_the_build_and_n"), [send](src/send_tests.rs#L26 "every_six_digit_code_reads_back") |
| Fixtures | the `tools/hwmatrix` fixtures parse alike in Rust; planted ones are refused at the same line | [fixtures](src/matrix_fixture_tests.rs#L30 "the_good_fixtures_parse") |

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/hwreport_proofs/Cargo.toml
```

Run on 2026-12-14: 87 tests passed, 0 failed, in 79 s including the build.

## Limits

The sweeps are seeded, so they cover the shapes the generators make, not
every possible log. The capsule I/O, the TPM quote and the carrier are not
run here; `hwreport --send` has not yet run on a machine
([hardware report](../../docs/hardware/hwreport.md)).
