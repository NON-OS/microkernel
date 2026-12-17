# nonos_eth_proof fuzz

cargo-fuzz target for the proof checker of [nonos_eth_proof](../README.md),
which settle runs on every eth_getProof answer. The node that sent the
proof, or whoever sits between it and settle, chooses every byte
([`Cargo.toml:33`](Cargo.toml#L33 "nonos_eth_proof")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`eth_proof`](fuzz_targets/eth_proof.rs#L47 "fuzz_target") | A root, a key and proof nodes, each node a little-endian u16 length and its bytes. No reader panics; a value returned lies inside one of the nodes given, and only when the first node hashes to the root; the RLP reader hands back only what it was given. | nightly ([list](../../../fuzz/targets.json#L338 "nonos_eth_proof")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_eth_proof/fuzz
cargo +nightly-2026-01-16 fuzz run eth_proof
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_eth_proof` plus the
target name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails
when a `[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an
entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes").

## Seeds and corpus

The run started from four proofs of mainnet block 26651102: an account, an
absent account and two storage slots. One hour on 2026-12-17, 100452872
runs and no crash, grew it; `cargo fuzz cmin` kept the 99 inputs in
`corpus/eth_proof/` that cover what the hour reached.
