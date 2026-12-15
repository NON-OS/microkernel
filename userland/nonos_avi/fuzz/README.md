# nonos_avi fuzz

cargo-fuzz target for the AVI demuxer of [nonos_avi](../README.md), whose input is any file opened
in the video player ([`Cargo.toml:17`](Cargo.toml#L17 "AVI"),
[`Cargo.toml:32`](Cargo.toml#L32 "nonos_avi")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`avi_parse`](fuzz_targets/avi_parse.rs#L32 "assert") | The whole-file parse, the split parse the player uses, and the chunk walk: none panics; every chunk lies inside the bytes given; an accepted file has a frame index no larger than its idx1 table allows. | nightly ([list](../../../fuzz/targets.json#L319 "avi_parse")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_avi/fuzz
cargo +nightly-2026-01-16 fuzz run avi_parse
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_avi` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-nonos_avi-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
