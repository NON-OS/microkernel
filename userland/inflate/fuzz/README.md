# inflate fuzz

cargo-fuzz target for the gzip, zlib and raw deflate readers of [nonos_inflate](../README.md),
whose input is any compressed body a page, a git remote or a package serves
([`Cargo.toml:17`](Cargo.toml#L17 "gzip"), [`Cargo.toml:32`](Cargo.toml#L32 "nonos_inflate")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`streams`](fuzz_targets/streams.rs#L36 "assert") | Any bytes as gzip, zlib and raw deflate, and as gzip members, under an output cap the first two bytes choose: none panics or runs on; no output passes its cap and no reader claims more input than it was given; a stream that decodes under a cap decodes to the same bytes under a larger one; and each member lies, in order, inside the bytes. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/inflate/fuzz
cargo +nightly-2026-01-16 fuzz run streams
```

CI names each target in `fuzz/targets.json` as crate `userland/inflate` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-inflate-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
