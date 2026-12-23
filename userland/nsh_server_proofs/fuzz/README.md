# nsh_server_proofs fuzz

cargo-fuzz targets for nsh_server: the host state machine fed client bytes before the hello, after
HOST_PROOF and during the session, and the NONOS shell a session runs
([`Cargo.toml:17`](Cargo.toml#L17 "nsh_server"),
[`Cargo.toml:39`](Cargo.toml#L39 "nsh_server_proofs"),
[`Cargo.toml:37`](Cargo.toml#L37 "nonos_shell")); see [nsh_server_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`nsh_server_feed`](fuzz_targets/nsh_server_feed.rs#L24 "fuzz_target") | The first byte picks the stage; the oracle in `kit::noise` checks what must hold at each stage ([`Cargo.toml:20`](Cargo.toml#L20 "kit::noise")). | not fuzzed in CI ([list](../../../fuzz/targets.json#L1525 "nsh_server_feed")) |
| [`nsh_shell_line`](fuzz_targets/nsh_shell_line.rs#L82 "assert") | Lines against a host whose registry, resolver and echoes the input chooses: only valid service names asked, only DNS names resolved, only ping echoes 1 to `PING_COUNT`. | not fuzzed in CI ([list](../../../fuzz/targets.json#L1410 "nsh_shell_line")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nsh_server_proofs/fuzz
python3 seed.py --out corpus
cargo +nightly-2026-01-16 fuzz run nsh_server_feed
```

CI names each target in `fuzz/targets.json` as crate `userland/nsh_server_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nsh_server_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

[`seed.py`](seed.py#L17 "Seed") writes one input of each shape into `corpus/nsh_server_feed/` under
`--out`. No target is seeded in CI. The corpus stays out of the tree (`.gitignore` line 2,
`corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `nsh_server_feed`, `nsh_shell_line`. These run only by hand.
