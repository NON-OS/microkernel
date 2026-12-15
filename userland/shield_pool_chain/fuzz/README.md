# shield_pool_chain fuzz

cargo-fuzz target for the logs of the depth 26 pool that
[shield_pool_chain](../README.md) reads from an RPC node. The logs come from outside the machine,
so any topics and data must be read or refused without a panic. It links the crate itself and
`stark8` from the shielded pool repository for keccak
([`Cargo.toml:34`](Cargo.toml#L34 "shield_pool_chain")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`logs`](fuzz_targets/logs.rs#L104 "fuzz_target") | A log that reads has two topics and data in 32-byte words. A payment carries 1186 bytes and its index in the second topic; a settlement carries a 1506-byte record and at most 4 indexes. The log the pool would emit for the event reads back as the same event. | nightly ([list](../../../fuzz/targets.json#L718 "shield_pool_chain")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/shield_pool_chain/fuzz
cargo +nightly-2026-01-16 fuzz run logs
```

CI names each target in `fuzz/targets.json` as crate `userland/shield_pool_chain` plus the
target name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes").

## Seeds and corpus

A corpus is committed: `corpus/logs/` (175 files). `cargo fuzz run logs` reads and grows it,
so a run starts from these inputs. `.gitignore` keeps any other corpus out.

## Limits

- Not run for this page (2026-12-15); the target checks only what its assertions name.
