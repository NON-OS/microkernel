# cdc_ecm_proofs fuzz

cargo-fuzz targets for the CDC-ECM USB Ethernet driver, whose `ecm` module
[cdc_ecm_proofs](../README.md) mounts from capsule_driver_cdc_ecm
([`lib.rs:6`](../src/lib.rs#L6 "capsule_driver_cdc_ecm")). They link that crate with its `fuzzing`
feature and the usbnet proof crate as `nonos_usbnet` ([`Cargo.toml:18`](Cargo.toml#L18 "fuzzing"),
[`Cargo.toml:19`](Cargo.toml#L19 "usbnet_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`cdc_ecm_rx`](fuzz_targets/cdc_ecm_rx.rs#L62 "assert") | Bulk IN transfers of any length, idle looks and errors among them, through `recv` on a bound device: never a panic; a frame handed up is the leading 14 to 1514 bytes of a transfer that ended short and did not follow one that filled the buffer; the bus error is passed up. | nightly ([list](../../../fuzz/targets.json)) |
| [`cdc_ecm_notice`](fuzz_targets/cdc_ecm_notice.rs#L54 "assert") | Notification endpoint bytes of any shape through `notice` and `watch` on QEMU usb-net with any interrupt wMaxPacketSize: never a panic; every notification read as the model in `cdc_ecm_notice_model.rs` says; one look in eight ticks; the link moves only on a well-formed NETWORK_CONNECTION to the bound interface; with the endpoint or GET_STATUS failing, or the device gone, a look fails only on a device that does not answer, and one that is gone is found gone. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/cdc_ecm_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run cdc_ecm_rx
```

CI names each target in `fuzz/targets.json` as crate `userland/cdc_ecm_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-cdc_ecm_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`.
`cdc_ecm_notice_model.rs` is a module of `cdc_ecm_notice`, not a target.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
