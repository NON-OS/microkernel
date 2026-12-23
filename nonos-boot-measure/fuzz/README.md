# nonos-boot-measure fuzz

cargo-fuzz targets for [nonos-boot-measure](../README.md), the measurement and gate code the loader
and the kernel run on the boot path. They link the crate
([`Cargo.toml:25`](Cargo.toml#L25 "nonos-boot-measure")), the attestation path reader
([`Cargo.toml:26`](Cargo.toml#L26 "nonos-attest-path")) and `p256` to check the signed boot-root
record ([`Cargo.toml:27`](Cargo.toml#L27 "p256")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`v4_parse`](fuzz_targets/v4_parse.rs#L31 "assert") | The v4 trailer reader on any bytes, for every kind and bound: no panic; an accepted trailer re-encodes to itself and its path and proof lie inside it. | not fuzzed in CI ([list](../../fuzz/targets.json#L1461 "v4_parse")) |
| [`v4_gate`](fuzz_targets/v4_gate.rs#L49 "assert") | The bootloader slot behind a v4 trailer, path and STARK, against the real enrolled fixture; the input is a list of edits to the honest trailer, and only the honest trailer itself is admitted. | not fuzzed in CI ([list](../../fuzz/targets.json#L1457 "v4_gate")) |
| [`tcg_log`](fuzz_targets/tcg_log.rs#L30 "assert") | The TCG log reader on any bytes: no panic; the growing prefix reads of the loader agree with the reads of the whole log by the kernel; a replayed log names no more than `MAX_EVENTS` events. | not fuzzed in CI ([list](../../fuzz/targets.json#L1453 "tcg_log")) |
| [`boot_record`](fuzz_targets/boot_record.rs#L51 "assert") | The boot-root record the release tool signed, under a list of edits: whatever `check` admits names the signed root and epoch 7; no edit makes another root or epoch verify. | nightly ([list](../../fuzz/targets.json#L222 "boot_record")) |
| [`pe_digest`](fuzz_targets/pe_digest.rs#L42 "assert") | The PE Authenticode digest on any bytes: no panic, and a digest does not move when the checksum field is rewritten, unless the raw data of a section covers that field. | not fuzzed in CI ([list](../../fuzz/targets.json#L1449 "pe_digest")) |
| [`record_parse`](fuzz_targets/record_parse.rs#L34 "assert") | Any bytes as an `.approval` record: `record::parse` never panics, accepts exactly the 104-byte records whose four root words are field elements, and what it accepts reads back to the same bytes. | nightly ([list](../../fuzz/targets.json#L239 "record_parse")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd nonos-boot-measure/fuzz
cargo +nightly-2026-01-16 fuzz run v4_parse
```

CI names each target in `fuzz/targets.json` as crate `nonos-boot-measure` plus the target name;
[`fuzz_targets.py`](../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]` here
is missing from it. The nightly [`fuzz.yml`](../../.github/workflows/fuzz.yml#L13 "cron") runs the
`ci` entries through [`fuzz-run.sh`](../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes
each unless an entry sets [`minutes`](../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`nonos-boot-measure-<target>` ([fuzz](../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 1, `corpus`). `boot_record`, `v4_gate` and `pe_digest`
start from fixtures compiled into the target and apply the input as edits.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `v4_parse`, `v4_gate`, `tcg_log`, `pe_digest`. These run only by hand.
