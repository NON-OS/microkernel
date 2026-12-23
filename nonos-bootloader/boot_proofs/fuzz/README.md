# boot_proofs fuzz

cargo-fuzz target for [boot_proofs](../README.md), the host crate that mounts loader source. It
links boot_proofs ([`Cargo.toml:18`](Cargo.toml#L18 "boot_proofs")) and drives the NV response
parsers of the TPM anti-rollback floor, `tpm_nv/floor_cmd.rs`
([`fuzz_targets/tpm_nv_answer.rs:17`](fuzz_targets/tpm_nv_answer.rs#L17 "floor_cmd")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`tpm_nv_answer`](fuzz_targets/tpm_nv_answer.rs#L40 "assert") | Over any bytes and any claimed length: an NV_Increment, NV_Write or NV_WriteLock succeeds only for a whole header with response code 0; an NV_Read gives a value only for code 0, parameter size 10 and an 8-byte TPM2B, and uninitialized only for `TPM_RC_NV_UNINITIALIZED`; never a panic and never a byte read past the length the transport gave. | nightly ([list](../../../fuzz/targets.json#L1270 "tpm_nv_answer")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd nonos-bootloader/boot_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run tpm_nv_answer
```

CI names each target in `fuzz/targets.json` as crate `nonos-bootloader/boot_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`nonos-bootloader-boot_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
