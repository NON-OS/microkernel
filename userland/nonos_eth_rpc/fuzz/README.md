# nonos_eth_rpc fuzz

cargo-fuzz target for the Ethereum JSON-RPC answer readers the wallet runs on every node reply, in
[nonos_eth_rpc](../README.md) ([`Cargo.toml:17`](Cargo.toml#L17 "JSON-RPC"),
[`Cargo.toml:33`](Cargo.toml#L33 "nonos_eth_rpc")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`rpc_reply`](fuzz_targets/rpc_reply.rs#L37 "assert") | HTTP framing, the batch object for an id, quantities, words, hashes, the receipt and the logs: no reader panics, and what each hands back lies inside what it was given or is a fixed-size value. | nightly ([list](../../../fuzz/targets.json#L335 "rpc_reply")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_eth_rpc/fuzz
cargo +nightly-2026-01-16 fuzz run rpc_reply
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_eth_rpc` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"),
under the slug `userland-nonos_eth_rpc-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
