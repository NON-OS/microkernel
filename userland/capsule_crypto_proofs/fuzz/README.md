# capsule_crypto_proofs fuzz

cargo-fuzz target for the crypto pool request decoder and the handlers that hold secrets, mounted
by [capsule_crypto_proofs](../README.md) from capsule_crypto, whose input is any request a capsule
sends ([`Cargo.toml:17`](Cargo.toml#L17 "crypto pool"),
[`Cargo.toml:32`](Cargo.toml#L32 "capsule_crypto_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`pool_requests`](fuzz_targets/pool_requests.rs#L63 "assert") | Any bytes as a request, answered by the AEAD, Ed25519, HMAC, HKDF or X25519 handler the op picks: none panics; every reply is one whole frame with the pool magic and version, the op of the handler, the flags and id of the request, a payload length that is the rest of the frame and a status of 0 or an errno; and a message an AEAD seals opens again to the same plaintext. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/capsule_crypto_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run pool_requests
```

CI names each target in `fuzz/targets.json` as crate `userland/capsule_crypto_proofs` plus the target name;
[`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a `[[bin]]`
here is missing from it. The nightly [`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron")
runs the `ci` entries through [`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"),
30 minutes each unless an entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"),
under the slug `userland-capsule_crypto_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
