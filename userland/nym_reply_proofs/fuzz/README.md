# nym_reply_proofs fuzz

cargo-fuzz targets for what net.nym reads from the gateway before any key opens it, compiled from
capsule_net_nym by [nym_reply_proofs](../README.md) ([`Cargo.toml:17`](Cargo.toml#L17 "net.nym"),
[`lib.rs:46`](../src/lib.rs#L46 "capsule_net_nym/src/ack/ledger")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`nym_inbound`](fuzz_targets/nym_inbound.rs#L40 "assert") | None panics. A fragment header reads back to its bytes; unpadding returns a prefix; a WebSocket frame never claims more than the buffer; a request decode returns exactly the declared payload; reply reassembly stays inside its set and byte bounds for fragments in any order. | nightly ([list](../../../fuzz/targets.json)) |
| [`nym_aead`](fuzz_targets/nym_aead.rs#L48 "assert") | AES-256-GCM-SIV `open` never panics; what `seal` makes opens back; one changed byte of the frame, of the AAD or of the nonce is refused. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nym_reply_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run nym_inbound
```

CI names each target in `fuzz/targets.json` as crate `userland/nym_reply_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-nym_reply_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
