# nym_topology_proofs fuzz

cargo-fuzz targets for the directory answer net.nym picks its route from, the TLS entry of its
gateways and the frames of its gateway handshake, compiled from capsule_net_nym by [nym_topology_proofs](../README.md) ([`Cargo.toml:12`](Cargo.toml#L12 "nym_topology_proofs"),
[`lib.rs:13`](../src/lib.rs#L13 "directory_sync")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`nym_directory`](fuzz_targets/nym_directory.rs#L77 "assert") | None panics. Each object split out is a braced piece of the answer, no more than asked; an admitted node has no special-purpose address (RFC 6890, written apart from the capsule's own test), ports in range and a layer fitting its role; a filter that refuses every exit admits none; the HTTP reader gives a body shorter than its answer. | nightly ([list](../../../fuzz/targets.json)) |
| [`nym_handshake`](fuzz_targets/nym_handshake.rs#L49 "assert") | Reading a gateway handshake frame never panics; a frame net.nym writes reads back to its data, whatever the data; a reply splits into key and material only at the material length. | nightly ([list](../../../fuzz/targets.json)) |
| [`nym_tls_entry`](fuzz_targets/nym_tls_entry.rs#L54 "fuzz_target!(") | Any bytes as a gateway record, and any name and port written into one: [`tls_entry`](../../capsule_net_nym/src/directory_sync/api/tls_entry.rs#L33 "pub fn tls_entry") takes an entry only with a name a certificate can carry, kept whole, of two RFC 1123 labels or more, the last holding a letter so no address literal, and a port in range ([`nym_tls_entry.rs:59`](fuzz_targets/nym_tls_entry.rs#L59 "an entry no certificate carries")); an entry written back as a record reads back the same ([`nym_tls_entry.rs:61`](fuzz_targets/nym_tls_entry.rs#L61 "written back")); and a record built from a name and a port is taken exactly when both hold, the name kept whole ([`nym_tls_entry.rs:76`](fuzz_targets/nym_tls_entry.rs#L76 "kept whole")). | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nym_topology_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run nym_directory
```

CI names each target in `fuzz/targets.json` as crate `userland/nym_topology_proofs` plus the
target name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails
when a `[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an
entry sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-nym_topology_proofs-<target>` ([fuzz](../../../fuzz/README.md)).
