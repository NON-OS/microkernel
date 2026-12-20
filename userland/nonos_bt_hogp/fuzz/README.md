# nonos_bt_hogp fuzz

A cargo-fuzz target for the readers in [nonos_bt_hogp](../README.md) of what a paired Bluetooth HID
peripheral sends: its Report Map, then its reports
([`Cargo.toml:31`](Cargo.toml#L31 "nonos_bt_hogp")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`report_map`](fuzz_targets/report_map.rs#L29 "fuzz_target!(") | Every field the map lays out lies inside its report, a report holds at most `HELD_MAX` keys, and an LED report is the length the map gives it. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

The first two input bytes say how much of the rest is the map, so a report can follow a map of
any length.

- [`parse`](../src/report/map/parse.rs#L29 "pub fn parse") lays out the map. Every field ends
  inside the report it belongs to
  ([`report_map.rs:37`](fuzz_targets/report_map.rs#L37 "a field past its report")).
- [`held`](../src/report/map/decode.rs#L44 "pub fn held") reads the keys of each input report,
  at most `HELD_MAX` ([`report_map.rs:42`](fuzz_targets/report_map.rs#L42 "HELD_MAX")).
  `pointer` reads the pointer state of the same report.
- [`leds`](../src/report/map/leds.rs#L30 "pub fn leds") builds each output report the length the
  map gives it ([`report_map.rs:49`](fuzz_targets/report_map.rs#L49 "octets")).

## Limits

- The GATT exchange that carries the map and the reports is not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/nonos_bt_hogp/fuzz
cargo +nightly-2026-01-16 fuzz run report_map -- -max_total_time=1800
```
