# nonos_hwreport

`nonos_hwreport` writes and reads back the hardware report a tester carries off a machine NONOS booted on: PCI ids, measured ACPI tables, the boot census, CPU and TPM identity words, benchmarks, what drivers bound, the image digest and a scrubbed boot log ([`lib.rs:17`](src/lib.rs#L17 "report")). `capsule_hwreport` writes it and `capsule_about` reads it; `hwreport_proofs`, `apps_proofs` and `demo_screen_proofs` test it (their `Cargo.toml`). What the report never carries is decided in this crate, not by its caller: no serial, UUID, MAC, network address, bus address or BAR ([`lib.rs:36`](src/lib.rs#L36 "never")).

## How it works

- Version 1 is one line per fact, opened by its kind, from `NONOS-HWREPORT 1` to `end <count>` ([`lib.rs:20`](src/lib.rs#L20 "NONOS")).
- Each line is built in scratch and goes in only if it fits with room for `end`, so a report that ran out of room still parses and says it was cut ([`report.rs:17`](src/report.rs#L17 "scratch")); the [`Sink`](src/sink.rs#L20 "Sink") takes nothing once a write does not fit.
- A log line naming a network, serial, UUID or user is dropped whole; other lines keep their words with MAC, IP, UUID and long hex or decimal runs masked ([`redact.rs:19`](src/redact.rs#L19 "personal")), and clock times, dates and `t=<ms>` stamps masked ([`redact_time.rs:17`](src/redact_time.rs#L17 "Times")).
- ACPI tables outside the [`HASHED`](src/acpi.rs#L30 "HASHED") allowlist keep only signature and length; MSDM and SLIC carry a product key ([`acpi.rs:19`](src/acpi.rs#L19 "MSDM")).
- Benchmarks are rounded to two significant digits ([`round`](src/bench.rs#L54 "round")); CPU leaf 3 has no field ([`cpu.rs:18`](src/cpu.rs#L18 "Leaf")).
- [`check`](src/parse.rs#L55 "check") refuses a mangled, cut or hand-edited report by the line that is wrong, and one whose log would leak outright.

## What it holds

| File | Holds |
|---|---|
| [`src/report.rs`](src/report.rs#L33 "Report"), `report_head.rs`, `sink.rs` | the writer and its fixed buffer |
| [`src/pci.rs`](src/pci.rs#L25 "Function"), `acpi.rs`, `census.rs`, `cpu.rs`, `tpm.rs`, `bench.rs`, `driver.rs`, `image.rs` | one line kind each |
| [`src/redact.rs`](src/redact.rs#L42 "scrub"), `redact_words.rs`, `redact_shapes.rs`, `redact_runs.rs`, `redact_time.rs` | the log scrubber |
| [`src/parse.rs`](src/parse.rs#L26 "Fault"), `parse_line.rs`, `parse_fields.rs`, `parse_rows.rs` | the reader |

## Run it

```
cargo test --manifest-path userland/nonos_hwreport/Cargo.toml
```

Run here on 2026-12-14: 0 tests in the crate itself; the properties are in `userland/hwreport_proofs` (not run here).

## Limits

- The scrubber works by word lists and value shapes; a private value in a shape it does not know is not caught.
- It formats and checks; collecting the facts on the machine is `capsule_hwreport`.
