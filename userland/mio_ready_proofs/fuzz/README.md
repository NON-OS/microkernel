# mio_ready_proofs fuzz

cargo-fuzz target for the NONOS readiness wire of mio, mounted by [mio_ready_proofs](../README.md)
from `vendor/mio` and net.sockets ([`Cargo.toml:2`](Cargo.toml#L2 "readiness"),
[`lib.rs:19`](../src/lib.rs#L19 "mio")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`mio_ready_parse`](fuzz_targets/mio_ready_parse.rs#L33 "assert") | Any bytes in the inbox of a selecting thread: the mio selector reads a doorbell exactly when the reader of net.sockets does, with the same seq, tokens and bits, and never panics. | nightly ([list](../../../fuzz/targets.json#L249 "mio_ready_parse")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/mio_ready_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run mio_ready_parse
```

CI names each target in `fuzz/targets.json` as crate `userland/mio_ready_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-mio_ready_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
