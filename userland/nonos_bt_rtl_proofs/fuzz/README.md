# nonos_bt_rtl_proofs fuzz

cargo-fuzz target for the RTL8821C Bluetooth firmware loader, in
nonos_bt_rtl ([`Cargo.toml:17`](Cargo.toml#L17 "RTL8821C"),
[`Cargo.toml:31`](Cargo.toml#L31 "nonos_bt_rtl")); see [nonos_bt_rtl_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`rtl_firmware`](fuzz_targets/rtl_firmware.rs#L84 "assert") | Any epatch file, config file and ROM version, often framed with the signatures and, by [`epatch`](fuzz_targets/rtl_firmware.rs#L50 "epatch"), a one-patch table for that ROM: nothing panics; a project read means the extension signature ends the file; a config passed carries its signature and length and its entries fill it exactly; a chosen patch lies within the file and holds at least four octets; the image is the patch with its last four octets the file's firmware version, then the config; and its fragments are the image, whole and in order, 252 octets each but a shorter last, numbered as `index` gives with data-end on the last only. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_bt_rtl_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run rtl_firmware
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_bt_rtl_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-nonos_bt_rtl_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run under cargo-fuzz for this page. On 2026-12-22 a plain build, with no
  coverage instrumentation, ran 89,529,017 inputs in 121 s without a failure: a
  smoke run, not a fuzzing campaign. The same build failed within two minutes
  with a config passed that its entries do not fill, and with the firmware
  version written in the wrong octet order. A target checks only what its
  assertions name.
- Only the RTL8821C project is accepted, as the loader accepts; the download
  over HCI is covered by the host tests, not here.
