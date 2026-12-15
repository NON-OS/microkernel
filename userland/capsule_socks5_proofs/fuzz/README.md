# capsule_socks5_proofs fuzz

cargo-fuzz target for what a client can send net.socks5: the request frame its serving loop decodes
and the handshake a fresh connection goes through ([`Cargo.toml:17`](Cargo.toml#L17 "socks5")),
compiled from the capsule by [capsule_socks5_proofs](../README.md)
([`Cargo.toml:32`](Cargo.toml#L32 "socks5_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`socks5_request`](fuzz_targets/socks5_request.rs#L48 "assert") | Neither reader panics. The request decode `ask` names exactly the bytes it was given; the handshake machine, fed any bytes in any pieces, sends replies that fit their buffer, relays after an open and parses nothing more, stays closed once closed, and holds no more than one request. | nightly ([list](../../../fuzz/targets.json#L290 "socks5_request")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/capsule_socks5_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run socks5_request
```

CI names each target in `fuzz/targets.json` as crate `userland/capsule_socks5_proofs` plus the
target name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-capsule_socks5_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
