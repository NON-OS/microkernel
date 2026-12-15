# nonos_git fuzz

cargo-fuzz targets for every reader of network or disk bytes in [nonos_git](../README.md)
([`Cargo.toml:17`](Cargo.toml#L17 "nonos_git"), [`Cargo.toml:31`](Cargo.toml#L31 "nonos_git")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`pktline`](fuzz_targets/pktline.rs#L27 "assert") | A pkt-line never claims bytes it does not have. | nightly ([list](../../../fuzz/targets.json#L447 "pktline")) |
| [`advert`](fuzz_targets/advert.rs#L25 "assert") | At most 64 capabilities, each 1 to 128 graphic ASCII bytes. | nightly ([list](../../../fuzz/targets.json#L411 "advert")) |
| [`fetch_reply`](fuzz_targets/fetch_reply.rs#L25 "assert") | The pack of a fetch reply starts with `PACK` and is the tail of the reply. | nightly ([list](../../../fuzz/targets.json#L431 "fetch_reply")) |
| [`pack`](fuzz_targets/pack.rs#L32 "assert") | With a matching trailer, every indexed object is found at its offset. | nightly ([list](../../../fuzz/targets.json#L439 "pack")) |
| [`delta`](fuzz_targets/delta.rs#L27 "assert") | Applying any delta to any base never yields more than 256 MiB. | nightly ([list](../../../fuzz/targets.json#L423 "delta")) |
| [`delta_encode`](fuzz_targets/delta_encode.rs#L29 "assert") | An unbounded delta always exists and rebuilds the target; a bound is never exceeded. | nightly ([list](../../../fuzz/targets.json#L427 "delta_encode")) |
| [`pack_index`](fuzz_targets/pack_index.rs#L23 "fuzz_target") | No panic on a `.idx` asked for an id it names and one it may not. | nightly ([list](../../../fuzz/targets.json#L443 "pack_index")) |
| [`index`](fuzz_targets/index.rs#L22 "fuzz_target") | No panic on a `.git/index` file. | nightly ([list](../../../fuzz/targets.json#L435 "index")) |
| [`tree`](fuzz_targets/tree.rs#L29 "assert") | Encoding keeps every name, mode and id, and encoding again changes nothing. | nightly ([list](../../../fuzz/targets.json#L451 "tree")) |
| [`commit`](fuzz_targets/commit.rs#L22 "fuzz_target") | No panic on a commit object. | nightly ([list](../../../fuzz/targets.json#L415 "commit")) |
| [`config`](fuzz_targets/config.rs#L31 "assert") | No panic; a value written reads back, and setting it twice is setting it once. | nightly ([list](../../../fuzz/targets.json#L419 "config")) |
| [`zlib`](fuzz_targets/zlib.rs#L24 "assert") | Inflate never panics; deflate then inflate gives back the input. | nightly ([list](../../../fuzz/targets.json#L455 "zlib")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_git/fuzz
cargo +nightly-2026-01-16 fuzz run pktline
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_git` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-nonos_git-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
