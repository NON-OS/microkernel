# emmc_proofs fuzz

cargo-fuzz targets for the eMMC and SD driver reading a hostile host and card, and the CSD and CID
a bad card answers, mounted by
[emmc_proofs](../README.md) from capsule_driver_sdhci and the host lists of the kernel
([`Cargo.toml:17`](Cargo.toml#L17 "eMMC"), [`lib.rs:34`](../src/lib.rs#L34 "capsule_driver_sdhci"),
[`lib.rs:26`](../src/lib.rs#L26 "emmc")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`emmc_volume`](fuzz_targets/emmc_volume.rs#L42 "fuzz_target!(") | Every register read and every command answered with the next input bytes: bring-up never panics or hangs (a hang is a libFuzzer timeout); a served disk has sectors, a bus width the host can drive and transfers inside the data region; CSD, CID, OCR, EXT_CSD, the READ/WRITE head check and the host lists hold their bounds alone. | nightly ([list](../../../fuzz/targets.json)) |
| [`emmc_card_regs`](fuzz_targets/emmc_card_regs.rs#L107 "fuzz_target!(") | Any 128 bits as a card's CSD and CID, held to a model read from the bits: an SD CSD gives a size only for version 1.0 with a block length of 512 to 2048 bytes, no larger than 32-bit byte addresses reach, or version 2.0, no larger than 32-bit sector addresses reach; its version agrees with byte or sector mode exactly as 1.0 or 2.0; an eMMC CSD with C_SIZE all ones defers to EXT_CSD; any CID gives a printable name inside its field, with no trailing space, the product name kept and each unprintable byte a `?`, the serial as eight hex digits of PSN, and one IDENTIFY sends. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/emmc_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run emmc_volume
cargo +nightly-2026-01-16 fuzz run emmc_card_regs
```

CI names each target in `fuzz/targets.json` as crate `userland/emmc_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-emmc_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- `emmc_volume` not run for this page (2026-12-14); a target checks only what its assertions name.
- `emmc_card_regs` run for 300 s on 2026-12-24, about 30 million inputs, no failure. Three
  planted faults, a block length of 4096 bytes taken, the DEL byte kept in a name and a version 2.0
  CSD agreeing with byte mode, each failed within seconds. It reads the registers alone; the
  bring-up on them is `emmc_volume`'s and the host tests' (`card_tests/sd/bad_registers.rs`).
