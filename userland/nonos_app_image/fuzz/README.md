# nonos_app_image fuzz

cargo-fuzz targets for the head and chunk list of an app image in [nonos_app_image](../README.md),
whose input is whatever a mirror or network path hands the installer
([`Cargo.toml:17`](Cargo.toml#L17 "chunk"), [`Cargo.toml:33`](Cargo.toml#L33 "nonos_app_image")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`image_head`](fuzz_targets/image_head.rs#L31 "assert") | Never a panic; an accepted head lies inside the total it names, its members tile the data, every name is a package name named once, the listed member is first and alone, and a parse of the head alone agrees with a parse of the whole. | nightly ([list](../../../fuzz/targets.json#L151 "image_head")) |
| [`chunk_list`](fuzz_targets/chunk_list.rs#L30 "assert") | Never a panic; accepted chunks tile the image, a list is taken by its own BLAKE3 and refused by any other pin, and no chunk outside the list is held. | nightly ([list](../../../fuzz/targets.json#L147 "chunk_list")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_app_image/fuzz
cargo +nightly-2026-01-16 fuzz run image_head
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_app_image` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nonos_app_image-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
