# nym_reply_proofs fuzz

cargo-fuzz target for what net.nym reads from the gateway before any key opens it, compiled from
capsule_net_nym by [nym_reply_proofs](../README.md) ([`Cargo.toml:17`](Cargo.toml#L17 "net.nym"),
[`lib.rs:43`](../src/lib.rs#L43 "capsule_net_nym")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`nym_inbound`](fuzz_targets/nym_inbound.rs#L40 "assert") | None panics. A fragment header reads back to its bytes; unpadding returns a prefix; a WebSocket frame never claims more than the buffer; a request decode returns exactly the declared payload; reply reassembly stays inside its set and byte bounds for fragments in any order. | nightly ([list](../../../fuzz/targets.json#L122 "nym_inbound")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nym_reply_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run nym_inbound
```

CI names each target in `fuzz/targets.json` as crate `userland/nym_reply_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-nym_reply_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
