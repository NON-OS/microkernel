# nonos_dev fuzz

cargo-fuzz targets for the bytes [nonos_dev](../README.md) reads from files a
person or a build leaves in an app folder: the manifest, the rewrite
`nonos dev ask` makes of it, and the recipe file under `out/`. The crate
links `nonos_dev` alone ([`Cargo.toml:35`](Cargo.toml#L35 "nonos_dev")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`manifest`](fuzz_targets/manifest.rs#L29 "fuzz_target") | Any bytes are read whole or refused, never a panic; a manifest that reads needs `run` and names no phrase in both lists; for every phrase, an ask that succeeds reads back as the same app with that phrase moved to `may ask for` and nothing else changed, and an ask on bytes that do not read is refused. | nightly ([list](../../../fuzz/targets.json#L75 "manifest")) |
| [`recipe`](fuzz_targets/recipe.rs#L27 "fuzz_target") | Any bytes read as a digest or as nothing, never a panic; a digest that reads writes back as exactly the bytes it came from, one line end aside. | nightly ([list](../../../fuzz/targets.json#L869 "recipe")) |

The seeds under `corpus/` are the four template manifests, one that asks
for a phrase, and two recipe files.

## Limits

A run here is the harness of libfuzzer-sys without AddressSanitizer; the
nightly job runs them under cargo-fuzz with it. On 2026-12-21, on a
4-core x86_64 container, `manifest` ran 8258651 inputs in 181 s and
`recipe` 109591482 in 61 s, with no failure.

## Run it

```sh
cd userland/nonos_dev/fuzz
cargo fuzz run manifest corpus/manifest
cargo fuzz run recipe corpus/recipe
```
