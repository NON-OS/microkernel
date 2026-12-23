# input_proofs fuzz

cargo-fuzz target for the report descriptor walk of
[hid_decode](../../hid_decode/src/report/parse.rs#L31 "parse"), the layout the USB HID driver
binds keyboards, mice and media keys by, and for its boot mouse reader
([`Cargo.toml:17`](Cargo.toml#L17 "report descriptor walk")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`hid_layout`](fuzz_targets/hid_layout.rs#L32 "body") | Any bytes as a descriptor, then a report: the walk never panics; in a layout it accepts, every bit, field and slot array ends inside the body of the longest report, a variable field is 1 to 32 bits and an array 1 to 6 slots of 1 to 16 bits; the boot mouse reader takes any report. | nightly, seeded ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/input_proofs/fuzz
python3 seed.py --out corpus/hid_layout
cargo +nightly-2026-01-16 fuzz run hid_layout corpus/hid_layout
```

CI names the target in `fuzz/targets.json` as crate `userland/input_proofs`, with `seed: true`
so [`seed.py`](seed.py#L60 "SEEDS") fills the corpus before the first run;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from the list. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs it through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

Four seeds, written out in `seed.py` from HID 1.11 items: the boot keyboard, the boot mouse,
four consumer control keys under report ID 2, and the keyboard and those keys in one descriptor.
No corpus is committed; `.gitignore` keeps it out of the tree. The body the fields are held to is
[`longest`](../../hid_decode/src/report/layout.rs#L56 "longest") less the report ID byte.

## Limits

- Run for 300 s from the seeds on 2026-12-21, about 18 million inputs, no failure. With the
  longest report taken one byte short as a planted fault, three seeded runs failed within 2 s;
  from an empty corpus the same fault was not found within 150 s.
- The i2c-HID walk is fuzzed by [i2c_hid_proofs](../../i2c_hid_proofs/fuzz/README.md); the bit
  reader of the USB HID capsule is fuzzed by `usb_hid_bits` in
  [usb_proofs](../../usb_proofs/fuzz/README.md).
