# spi_hid_proofs fuzz

cargo-fuzz target for what a touchpad over SPI answers the driver: the header of an input report,
the body read after it, and the device descriptor, as read by the protocol core
[`nonos_spi_hid`](../../nonos_spi_hid/src/lib.rs#L27 "mod input")
([`Cargo.toml:31`](Cargo.toml#L31 "nonos_spi_hid")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`spi_hid_input`](fuzz_targets/spi_hid_input.rs#L32 "assert") | Any bytes as a header, a body and a descriptor: none of the readers panics; a header is taken only with its version and sync byte and names a body of whole words no larger than a transfer carries; a body is taken only with all the content its own length names, and that content is the bytes after its head; a descriptor is taken only when it names its own length as the one known. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/spi_hid_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run spi_hid_input
```

CI names the target in `fuzz/targets.json` as crate `userland/spi_hid_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from the list. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs it through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

No seed script and no committed corpus: every input splits into a header, a body and a
descriptor, so libFuzzer reaches each reader from its first inputs, and `.gitignore` keeps the
corpus out of the tree. The body cap is
[`BODY_MAX`](../../nonos_spi_hid/src/facts.rs#L57 "BODY_MAX"), a transfer less its frame head.

## Limits

- Run for 300 s on 2026-12-21, about 75 million inputs, no failure. With the body cap taken one
  word past `BODY_MAX` as a planted fault, the run failed within 150 s.
- The firmware serial-bus record and the report shaping of the driver are not fuzzed here; the tests
  of the proof crate cover them.
