# nonos_nox_chunks fuzz

cargo-fuzz targets for the escrow records a seller or an agent hands the buyer, in
[nonos_nox_chunks](../README.md) ([`Cargo.toml:5`](Cargo.toml#L5 "escrow"),
[`Cargo.toml:21`](Cargo.toml#L21 "nonos_nox_chunks")). They use the host X25519 and Keccak the crate
tests use ([`Cargo.toml:24`](Cargo.toml#L24 "x25519-dalek")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`readers`](fuzz_targets/readers.rs#L26 "assert") | Offer, escrow pin, proof of work field, sealed answer, vault wrap, delivery and dispute: each refuses or reads without a panic; a record read writes back to its bytes; a dispute proves its chunk under the given roots. | nightly ([list](../../../fuzz/targets.json#L703 "readers")) |
| [`escrow`](fuzz_targets/escrow.rs#L37 "assert") | Any content, key and secrets through the whole escrow: the sealed offer opens to itself, `check_offer` passes it, the revealed key delivers the content, a flipped cipher byte is refused as that chunk. | nightly ([list](../../../fuzz/targets.json#L707 "escrow")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_nox_chunks/fuzz
cargo +nightly-2026-01-16 fuzz run readers
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_nox_chunks` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nonos_nox_chunks-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

A corpus is committed: `corpus/readers/` (124 files), `corpus/escrow/` (18 files).
`cargo fuzz run <target>` reads and grows `corpus/<target>/`, so a run starts from these inputs;
there is no seed script. `.gitignore` line 2 (`corpus/*`) keeps any other corpus out.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
