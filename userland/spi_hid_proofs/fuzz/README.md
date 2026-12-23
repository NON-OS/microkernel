# spi_hid_proofs fuzz

cargo-fuzz targets for what a touchpad over SPI answers the driver: the header of an input report,
the body read after it, and the device descriptor, as read by the protocol core
[`nonos_spi_hid`](../../nonos_spi_hid/src/lib.rs#L27 "mod input")
([`Cargo.toml:31`](Cargo.toml#L31 "nonos_spi_hid")); and what driver.spi0 answers the driver
with, read by [`spi/wire.rs`](../../capsule_driver_spi_hid/src/spi/wire.rs#L60 "pub fn reply").

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`spi_hid_input`](fuzz_targets/spi_hid_input.rs#L32 "assert") | Any bytes as a header, a body and a descriptor: none of the readers panics; a header is taken only with its version and sync byte and names a body of whole words no larger than a transfer carries; a body is taken only with all the content its own length names, and that content is the bytes after its head; a descriptor is taken only when it names its own length as the one known. | nightly ([list](../../../fuzz/targets.json)) |
| [`spi_wire`](fuzz_targets/spi_wire.rs#L50 "assert") | Any bytes as what driver.spi0 answers: a reply is taken only with the magic of the wire and a payload length of at least its status that fits in the bytes it came in; its data is exactly the payload after the status, given only for a status of 0; any other status is handed up as it came, and a reply not taken is the wire I/O error. | nightly ([list](../../../fuzz/targets.json)) |
| [`mouse_report`](fuzz_targets/mouse_report.rs#L37 "fuzz_target!(") | Any bytes as a report the driver reads when the descriptor of its device could not be read: [`parse_report`](../../capsule_driver_spi_hid/src/input/parse_report.rs#L23 "pub fn parse_report") takes a sample only from a report whose length prefix holds five bytes to as many as were read ([`mouse_report.rs:40`](fuzz_targets/mouse_report.rs#L40 "a length prefix of")), and it is the buttons, X, Y and wheel after the prefix, past a report ID only when one leads a body long enough to carry it ([`mouse_report.rs:43`](fuzz_targets/mouse_report.rs#L43 "buttons")). | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/spi_hid_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run spi_hid_input
cargo +nightly-2026-01-16 fuzz run spi_wire
```

CI names each target in `fuzz/targets.json` as crate `userland/spi_hid_proofs` plus its target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from the list. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs them through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

No seed script and no committed corpus: every input splits into a header, a body and a
descriptor, so libFuzzer reaches each reader from its first inputs, and `.gitignore` keeps the
corpus out of the tree. The body cap is
[`BODY_MAX`](../../nonos_spi_hid/src/facts.rs#L57 "BODY_MAX"), a transfer less its frame head.

## Limits

- `spi_hid_input` run for 300 s on 2026-12-21, about 75 million inputs, no failure. With the body cap taken one
  word past `BODY_MAX` as a planted fault, the run failed within 150 s.
- `spi_wire` run for 300 s on 2026-12-23, about 89 million inputs, no failure. With a payload
  length shorter than the status taken as an empty reply as a planted fault, it failed within 1 s.
- The firmware serial-bus record and the report shaping of the driver are not fuzzed here; the tests
  of the proof crate cover them.
