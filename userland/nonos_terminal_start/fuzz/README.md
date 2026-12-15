# nonos_terminal_start fuzz

cargo-fuzz target for the frames that pass between the Marketplace window and the Terminal,
read and written by [nonos_terminal_start](../README.md). It links the crate itself
([`Cargo.toml:33`](Cargo.toml#L33 "nonos_terminal_start")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`frames`](fuzz_targets/frames.rs#L29 "fuzz_target") | Any bytes are read whole or refused, never a panic. A request, a start of a release and a reply that read are written back to the same bytes, and a reply never reads under the sequence number of another request. | nightly ([list](../../../fuzz/targets.json#L714 "nonos_terminal_start")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_terminal_start/fuzz
cargo +nightly-2026-01-16 fuzz run frames
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_terminal_start` plus the
target name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes").

## Seeds and corpus

A corpus is committed: `corpus/frames/` (67 files). `cargo fuzz run frames` reads and grows it,
so a run starts from these inputs. `.gitignore` keeps any other corpus out.

## Limits

- Not run for this page (2026-12-15); the target checks only what its assertions name.
