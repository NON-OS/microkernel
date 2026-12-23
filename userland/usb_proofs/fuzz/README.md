# usb_proofs fuzz

cargo-fuzz target for the configuration descriptor a USB device answers with, walked by the USB
HID driver for the HID interrupt IN endpoints it binds
([`parse.rs:33`](../../capsule_driver_usb_hid/src/descriptors/parse.rs#L33 "hid_bindings")), as
[usb_proofs](../README.md) mounts it ([`Cargo.toml:31`](Cargo.toml#L31 "usb_proofs"),
[`lib.rs:8`](../src/lib.rs#L8 "descriptors")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`usb_hid_config`](fuzz_targets/usb_hid_config.rs#L43 "assert") | Any bytes as a configuration descriptor: the walk never panics; a configuration it accepts names its own total length within the bytes; it binds at most [`MAX_HID_BINDINGS`](../../capsule_driver_usb_hid/src/protocol/limits.rs#L25 "MAX_HID_BINDINGS") endpoints, each an interrupt IN endpoint other than endpoint 0 with a polling interval, a packet size of at most 2047 bytes and an endpoint record of that address in the bytes. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/usb_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run usb_hid_config
```

CI names the target in `fuzz/targets.json` as crate `userland/usb_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from the list. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs it through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

No seed script and no committed corpus: libFuzzer reaches accepted configurations with HID
endpoints from an empty corpus, and `.gitignore` keeps the corpus out of the tree.

## Limits

- Run for 120 s on 2026-12-22, about 14 million inputs, no failure. With the check that refuses a
  polling interval of zero taken out as a planted fault, the run failed within 150 s.
- The report descriptor walk is fuzzed by [input_proofs](../../input_proofs/fuzz/README.md); the
  enumeration and the interrupt polling are covered by the tests of the proof crate.
