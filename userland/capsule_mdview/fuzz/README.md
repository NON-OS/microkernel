# mdview fuzz

cargo-fuzz target for the layout of [capsule_mdview](../README.md): any `/readme.txt` through
pulldown-cmark, the viewer's block parse and its wrap, mounted through the host-side
[layout_tests](../layout_tests/Cargo.toml) crate ([`Cargo.toml:32`](Cargo.toml#L32 "mdview_layout_tests")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`readme`](fuzz_targets/readme.rs#L51 "assert") | Any bytes the viewer would lay out, up to its 64 KiB budget and valid UTF-8, the content width chosen by the first two bytes: the parse and the wrap never panic or run on; every word of a block reaches a line, in order; and a line of more than one word is no wider than its block's limit. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/capsule_mdview/fuzz
cargo +nightly-2026-01-16 fuzz run readme
```

CI names the target in `fuzz/targets.json` as crate `userland/capsule_mdview` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-capsule_mdview-readme` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`.
Markdown files of the repository, behind two width bytes, make good seeds.

## Limits

- Not run for this page (2026-12-24); a target checks only what its assertions name.
