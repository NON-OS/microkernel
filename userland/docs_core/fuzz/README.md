# docs_core fuzz

cargo-fuzz targets for [nonos_docs_core](../README.md): Markdown pages through the parser,
the wrap and the pack writer, and any bytes through the pack reader
([`Cargo.toml:32`](Cargo.toml#L32 "nonos_docs_core")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`pages`](fuzz_targets/pages.rs#L103 "assert") | Any bytes as a page, the line width chosen by the first byte: the parse, anchors, outline and wrap never panic or run on; the tree nests no deeper than the pack reader reads; no wrapped line is wider than the limit; the tree packs and reads back to itself; and a pack built of the page opens and reads its page. | nightly ([list](../../../fuzz/targets.json)) |
| [`packs`](fuzz_targets/packs.rs#L64 "assert") | Any bytes as a pack and as an encoded block tree: neither panics or runs on, no tree read back nests past the reader's depth, and a pack that opens reads every page, keeps each section within its pages and answers a search within them. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/docs_core/fuzz
cargo +nightly-2026-01-16 fuzz run pages
cargo +nightly-2026-01-16 fuzz run packs
```

CI names each target in `fuzz/targets.json` as crate `userland/docs_core` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-docs_core-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`.
The pages under `docs/` make good seeds for `pages`, and packs built of them for `packs`.

## Limits

- Not run for this page (2026-12-24); a target checks only what its assertions name.
