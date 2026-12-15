# user_files_proofs fuzz

cargo-fuzz target for the reader of client requests of the user-files broker and its manifest and
slot decoders, mounted by [user_files_proofs](../README.md)
([`Cargo.toml:17`](Cargo.toml#L17 "user-files"),
[`Cargo.toml:33`](Cargo.toml#L33 "nonos_user_files")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`user_files_wire`](fuzz_targets/user_files_wire.rs#L32 "fuzz_target") | Any bytes as one request, a stream of requests, a manifest body and a slot: the broker answers each with a whole reply and never panics (`user_files_proofs::fuzz_input`). | nightly ([list](../../../fuzz/targets.json#L143 "user_files_wire")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/user_files_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run user_files_wire
```

CI names each target in `fuzz/targets.json` as crate `userland/user_files_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-user_files_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
