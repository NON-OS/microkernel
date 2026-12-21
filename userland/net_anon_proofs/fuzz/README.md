# net_anon_proofs fuzz

cargo-fuzz target for the SOCKS front of net.anon, compiled from capsule_net_anon by
[net_anon_proofs](../README.md) ([`Cargo.toml:12`](Cargo.toml#L12 "net_anon_proofs"),
[`lib.rs:59`](../src/lib.rs#L59 "request")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`anon_socks`](fuzz_targets/anon_socks.rs#L44 "assert") | A SOCKS5 greeting, a username and password and a CONNECT request (RFC 1928, RFC 1929) never panic, take no more bytes than they were given, read back as the bytes sent, and read as incomplete for every shorter prefix. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/net_anon_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run anon_socks
```

CI names each target in `fuzz/targets.json` as crate `userland/net_anon_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an
entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-net_anon_proofs-<target>` ([fuzz](../../../fuzz/README.md)).
