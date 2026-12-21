# ccid_proofs fuzz

cargo-fuzz target for what a CCID smart-card reader sends the driver: its configuration
descriptors and every transfer it hands up, read by the CCID core
[ccid_proofs](../README.md) mounts ([`Cargo.toml:17`](Cargo.toml#L17 "reader lookup"),
[`lib.rs:8`](../src/lib.rs#L8 "ccid")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ccid_reader`](fuzz_targets/ccid_reader.rs#L41 "assert") | Any bytes as descriptors, then transfers: the reader lookup never panics and keeps no message size past 4 KiB; the data of a reply is exactly the dwLength it names, inside the transfer; a slot notice marks no slot the reader does not have; the ATR check takes any length. | nightly ([list](../../../fuzz/targets.json#L338 "ccid_reader")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/ccid_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run ccid_reader
```

CI names the target in `fuzz/targets.json` as crate `userland/ccid_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from the list. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs it through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run").

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and reaches a smart-card interface
with its class descriptor on its own, and `.gitignore` keeps the corpus out of the tree. The
4 KiB the target holds the lookup to is the
[`MESSAGE_MAX`](../../capsule_driver_ccid/src/ccid/reader.rs#L33 "MESSAGE_MAX") of the driver.

## Limits

- Run for 180 s on 2026-12-21, about 17 million inputs, no failure. Two planted faults, the
  message cap dropped and the data of a reply cut one byte short, each failed within 150 s.
- The exchange with its waits and time extensions is not fuzzed here; the seeded sweeps of the
  proof crate cover it.
