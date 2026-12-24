# nonos_hid_decode fuzz

A cargo-fuzz target for the readers in [nonos_hid_decode](../README.md) of what a USB HID device
sends: its report descriptor, a boot keyboard report and a boot mouse report
([`Cargo.toml:32`](Cargo.toml#L32 "nonos_hid_decode")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`hid_report`](fuzz_targets/hid_report.rs#L79 "fuzz_target!(") | Every field and bit a kept layout names lies inside the longest report it measured; a Caps Lock light lies inside its output report and its report lights that bit alone; a descriptor always walks to the same layout. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

Every input is read three ways:

- **[`report::parse`](../src/report/parse.rs#L31 "pub fn parse"):** the input is a report
  descriptor. A layout it keeps has the key slots, the modifier bits, the media bits and the
  pointer fields inside the longest input report it measured
  ([`hid_report.rs:51`](fuzz_targets/hid_report.rs#L51 "fn layout")), and its Caps Lock light
  inside its output report, the light's report lighting that bit alone
  ([`hid_report.rs:67`](fuzz_targets/hid_report.rs#L67 "the light past its report")). The same
  bytes walk to the same layout ([`hid_report.rs:82`](fuzz_targets/hid_report.rs#L82 "two layouts")).
- **[`BootReport::parse`](../src/boot_report.rs#L34 "pub fn parse"):** the input is a boot
  keyboard report, taken only at exactly eight bytes.
- **[`mouse_event`](../src/mouse_report.rs#L31 "pub fn mouse_event"):** the input is a boot
  mouse report. An event keeps only the five button bits.

## Limits

- Run for 300 s on 2026-12-23, about 33 million inputs, no failure. With the mouse button mask
  dropped as a planted fault, it failed within 2 s.
- The driver reads a report through the layout in its own capsule; that bit reader is fuzzed
  against a model by `usb_hid_bits` in [usb_proofs](../../usb_proofs/fuzz/README.md).
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/hid_decode/fuzz
cargo +nightly-2026-01-16 fuzz run hid_report -- -max_total_time=1800
```
