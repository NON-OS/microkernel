# gitcred_proofs fuzz

cargo-fuzz target for the git credential keyring. It links nonos_gitcred directly, not through the
proof crate ([`Cargo.toml:20`](Cargo.toml#L20 "nonos_gitcred")); see [gitcred_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`gitcred_wire`](fuzz_targets/gitcred_wire.rs#L34 "assert") | Every request frame, sealed entry and index: no decoder panics; an entry and an index re-encode to their bytes; an index never names a generation past its counter; a table driven by decoded requests never releases without the grant of the person and holds at most `SLOTS`; a RELEASE reply builds a header with no CR or LF but its own ending. | nightly ([list](../../../fuzz/targets.json#L395 "gitcred_wire")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/gitcred_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run gitcred_wire
```

CI names each target in `fuzz/targets.json` as crate `userland/gitcred_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-gitcred_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
