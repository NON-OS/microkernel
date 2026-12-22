# nonos_bt_hci_proofs fuzz

cargo-fuzz target for the UART transports of the Bluetooth host, in
nonos_bt_hci ([`Cargo.toml:17`](Cargo.toml#L17 "UART"),
[`Cargo.toml:31`](Cargo.toml#L31 "nonos_bt_hci")); see [nonos_bt_hci_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`uart`](fuzz_targets/uart.rs#L41 "assert") | A line from a controller read three ways: the H4 reader hands back only packets within the bound for their indicator, and nothing after it refuses one; SLIP frames stay within `FRAME_MAX`, and a frame that opens as a Three-wire packet builds back to the same octets; a Three-wire side keeps no payload past the length field and no more packets in flight than its window. Nothing panics. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_bt_hci_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run uart
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_bt_hci_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-nonos_bt_hci_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run under cargo-fuzz for this page. On 2026-12-21 a plain build, with no
  coverage instrumentation, ran 48,890,347 inputs in 120 s without a failure: a
  smoke run, not a fuzzing campaign. A target checks only what its assertions name.
