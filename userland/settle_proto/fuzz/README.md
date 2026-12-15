# settle_proto fuzz

cargo-fuzz target for each request and reply body of settle, in [settle_proto](../README.md), which
the wallet, the meter, the store and the installer read ([`Cargo.toml:5`](Cargo.toml#L5 "settle"),
[`Cargo.toml:19`](Cargo.toml#L19 "nonos_settle_proto")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`replies`](fuzz_targets/replies.rs#L19 "assert") | Each reader refuses or reads without a panic, and what it reads writes back to the very bytes, so no two byte strings read as one. | nightly ([list](../../../fuzz/targets.json#L691 "replies")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/settle_proto/fuzz
cargo +nightly-2026-01-16 fuzz run replies
```

CI names each target in `fuzz/targets.json` as crate `userland/settle_proto` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-settle_proto-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

A corpus is committed: `corpus/replies/` (131 files). `cargo fuzz run <target>` reads and grows
`corpus/<target>/`, so a run starts from these inputs; there is no seed script. `.gitignore` line 2
(`corpus/*`) keeps any other corpus out.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
