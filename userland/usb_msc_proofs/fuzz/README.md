# usb_msc_proofs fuzz

cargo-fuzz target for the readers of device and xHCI answers in the USB mass-storage driver, mounted
by [usb_msc_proofs](../README.md) from capsule_driver_usb_msc, with the UAS status reader of
nonos_uas ([`Cargo.toml:17`](Cargo.toml#L17 "mass-storage"),
[`lib.rs:17`](../src/lib.rs#L17 "capsule_driver_usb_msc"),
[`Cargo.toml:31`](Cargo.toml#L31 "nonos_uas")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`usb_msc`](fuzz_targets/usb_msc.rs#L42 "assert") | No reader panics; a configuration binds 1 to `MAX_BINDINGS` interfaces with IN and OUT bulk endpoints and bursts at most 15; a CSW passes only when it echoes the tag; READ CAPACITY(16) never wraps; an xHCI reply names no data past what came or the buffer. | nightly ([list](../../../fuzz/targets.json#L269 "usb_msc")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/usb_msc_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run usb_msc
```

CI names each target in `fuzz/targets.json` as crate `userland/usb_msc_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-usb_msc_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
