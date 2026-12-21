# anon_link_proofs fuzz

cargo-fuzz target for the proof of relay identity on a net.anon link, compiled by
[anon_link_proofs](../README.md): the CERTS cell split, the Ed25519 certificate reader, the chain
check that binds the TLS certificate to the relay identity, and VERSIONS
([`Cargo.toml:18`](Cargo.toml#L18 "CERTS"), [`Cargo.toml:34`](Cargo.toml#L34 "anon_link_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`anon_link_certs`](fuzz_targets/anon_link_certs.rs#L40 "assert") | Every reader runs without a panic; a CERTS cell splits into exactly the entries it counts, each the bytes its length names; VERSIONS agrees only on the highest version both ends list; and no CERTS cell binds the captured TLS certificate (or the input itself) to an identity it was not signed for; that would be a forged relay. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/anon_link_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run anon_link_certs
```

CI names each target in `fuzz/targets.json` as crate `userland/anon_link_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-anon_link_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `anon_link_certs`. These run only by hand.
