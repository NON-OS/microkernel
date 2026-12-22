# iwlwifi_proofs fuzz

cargo-fuzz targets for the receive side, the PNVM file and the join handshake of the Intel Wi-Fi driver, whose firmware module
[iwlwifi_proofs](../README.md) mounts from capsule_driver_iwlwifi
([`mounts_radio.rs:8`](../src/mounts_radio.rs#L8 "capsule_driver_iwlwifi")). It links the proof
crate with its `fuzzing` feature, its libc shim and nonos_wifi_core
([`Cargo.toml:18`](Cargo.toml#L18 "fuzzing"), [`Cargo.toml:19`](Cargo.toml#L19 "libc_shim"),
[`Cargo.toml:20`](Cargo.toml#L20 "nonos_wifi_core")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`iwlwifi_rx`](fuzz_targets/iwlwifi_rx.rs#L78 "assert") | `Dev::drain` in each CSR layout (AX210, BZ, 22000) over any used ring, closed index and buffers, then every frame notification through `rx_data::parse` and `rx_frame::parse`: nothing panics; the packets handed on are exactly those the documented reading gives; every buffer is wiped before it goes back; each frame read is the reading Linux gives, inside its packet, or refused. | nightly ([list](../../../fuzz/targets.json)) |
| [`iwlwifi_pnvm`](fuzz_targets/iwlwifi_pnvm.rs#L83 "assert") | Any PNVM file, often built TLV by TLV from the kinds `pnvm::parse` reads, or one matching section of any number of chunks: nothing panics; a section found has one to `MAX_CHUNKS` chunks, each inside the file, and is found the same twice; what `reserve` sets aside for the adapter covers that section's area. | nightly ([list](../../../fuzz/targets.json)) |
| [`eapol_rx`](fuzz_targets/eapol_rx.rs#L34 "fuzz_target!(") | Any bytes as a data frame a station hears while it joins: [`eapol_payload`](../../capsule_driver_iwlwifi/src/firmware/gen3/join/exchange/eapol.rs#L22 "pub fn eapol_payload") takes a payload only from an unprotected data frame the access point sent to this station, and it is the bytes after the header and the LLC/SNAP EAPOL type ([`eapol_rx.rs:63`](fuzz_targets/eapol_rx.rs#L63 "the rest of the frame")); a frame this station builds for the access point is never taken back as one sent to it ([`eapol_rx.rs:68`](fuzz_targets/eapol_rx.rs#L68 "its own frame read back")). | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/iwlwifi_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run iwlwifi_rx
```

CI names each target in `fuzz/targets.json` as crate `userland/iwlwifi_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-iwlwifi_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`). The other files in `fuzz_targets/` are
modules of `iwlwifi_rx`: the drain, packet and frame models and the buffer fill.

## Limits

- `iwlwifi_rx` was not run for this page (2026-12-14); a target checks only what its
  assertions name.
- On 2026-12-22 a plain build of `iwlwifi_pnvm`, with no coverage
  instrumentation, ran 16,777,117 inputs in 121 s without a failure: a smoke
  run, not a fuzzing campaign. The same build failed within two minutes with
  the chunk limit dropped, and with `reserve` taking the last section
  rather than the largest.
