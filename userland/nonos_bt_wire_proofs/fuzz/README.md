# nonos_bt_wire_proofs fuzz

cargo-fuzz target for the readers of controller and peer bytes of the Bluetooth host, in
nonos_bt_wire ([`Cargo.toml:17`](Cargo.toml#L17 "Bluetooth"),
[`Cargo.toml:31`](Cargo.toml#L31 "nonos_bt_wire")); see [nonos_bt_wire_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`bt_wire`](fuzz_targets/bt_wire.rs#L48 "assert") | Each packet read as an HCI event and as ACL: no reader panics; lengths match their headers; a handle never passes `HANDLE_MAX`; report lists hold their count with at most 31 octets of advertising data; the reassembler hands back only whole basic frames; an LE signaling reply keeps the request identifier. | nightly ([list](../../../fuzz/targets.json#L261 "bt_wire")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_bt_wire_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run bt_wire
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_bt_wire_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nonos_bt_wire_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
