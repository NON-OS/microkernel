# input_proofs fuzz

cargo-fuzz target for the report descriptor walk of
[hid_decode](../../hid_decode/src/report/parse.rs#L31 "parse"), the layout the USB HID driver
binds keyboards, mice and media keys by, and for its boot mouse reader
([`Cargo.toml:17`](Cargo.toml#L17 "report descriptor walk")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`hid_layout`](fuzz_targets/hid_layout.rs#L32 "body") | Any bytes as a descriptor, then a report: the walk never panics; in a layout it accepts, every bit, field and slot array ends inside the body of the longest report, a variable field is 1 to 32 bits and an array 1 to 6 slots of 1 to 16 bits; the boot mouse reader takes any report. | nightly ([list](../../../fuzz/targets.json#L330 "hid_layout")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/input_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run hid_layout
```

CI names the target in `fuzz/targets.json` as crate `userland/input_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from the list. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs it through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and reaches accepted layouts on its
own, and `.gitignore` keeps the corpus out of the tree. The body the fields are held to is
[`longest`](../../hid_decode/src/report/layout.rs#L56 "longest") less the report ID byte.

## Limits

- Run for 600 s on 2026-12-21, about 70 million inputs, no failure. A planted fault, the longest
  report taken one byte short, was not found from an empty corpus within 150 s.
- The i2c-HID walk is fuzzed by [i2c_hid_proofs](../../i2c_hid_proofs/fuzz/README.md); the report
  decoders of the USB HID capsule itself are not fuzzed here.
