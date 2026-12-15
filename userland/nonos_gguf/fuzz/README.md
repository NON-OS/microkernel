# nonos_gguf fuzz

cargo-fuzz target for the GGUF header reader of [nonos_gguf](../README.md)
([`Cargo.toml:4`](Cargo.toml#L4 "GGUF"), [`Cargo.toml:20`](Cargo.toml#L20 "nonos_gguf")). In-crate
tests under `src/tests/` run the same property on every `cargo test`
([`Cargo.toml:6`](Cargo.toml#L6 "property")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`parse`](fuzz_targets/parse.rs#L27 "assert") | Any bytes refused or accepted without a panic; an accepted file has its data inside the input, a data start on its alignment, and no more tensors than the default limit. | not fuzzed in CI ([list](../../../fuzz/targets.json#L671 "parse")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_gguf/fuzz
cargo +nightly-2026-01-16 fuzz run parse
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_gguf` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-nonos_gguf-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `parse`. These run only by hand.
