# nonos_brotli fuzz

cargo-fuzz target for the Brotli decoder of [nonos_brotli](../README.md), whose input is the table
stream of any WOFF2 font a page serves ([`Cargo.toml:17`](Cargo.toml#L17 "Brotli"),
[`Cargo.toml:32`](Cargo.toml#L32 "nonos_brotli")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`brotli_decompress`](fuzz_targets/brotli_decompress.rs#L33 "assert") | Any stream under an output cap the first two bytes choose: none panics or runs on; a stream decoded is no longer than its cap; and one that decodes under a cap decodes to the same bytes under a larger one. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_brotli/fuzz
cargo +nightly-2026-01-16 fuzz run brotli_decompress
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_brotli` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-nonos_brotli-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
