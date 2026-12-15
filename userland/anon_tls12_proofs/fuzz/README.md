# anon_tls12_proofs fuzz

cargo-fuzz target for the TLS 1.2 client of net.anon, compiled by [anon_tls12_proofs](../README.md):
a whole handshake driven by whatever the server sends, and each message reader on its own
([`Cargo.toml:18`](Cargo.toml#L18 "TLS")). It links the proof crate with its libc and TLS shims
([`Cargo.toml:34`](Cargo.toml#L34 "anon_tls12_proofs"),
[`Cargo.toml:35`](Cargo.toml#L35 "anon_tls12_proofs_shim"),
[`Cargo.toml:36`](Cargo.toml#L36 "anon_tls12_proofs_tls")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`anon_tls12`](fuzz_targets/anon_tls12.rs#L54 "fuzz_target") | No panic: the handshake runs with the replay seed, so a recorded OpenSSL flight completes and its mutations reach every later step; `take`, `server_hello`, `certificate`, `certificate_request`, `key_exchange` and `spki` are also driven alone. | not fuzzed in CI ([list](../../../fuzz/targets.json#L769 "anon_tls12")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/anon_tls12_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run anon_tls12
```

CI names each target in `fuzz/targets.json` as crate `userland/anon_tls12_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-anon_tls12_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`). The comment in `Cargo.toml` suggests seeding
the corpus by hand with the recorded OpenSSL flights in `../vectors`
([`Cargo.toml:21`](Cargo.toml#L21 "vectors")).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- Not fuzzed in CI: `anon_tls12`. These run only by hand.
