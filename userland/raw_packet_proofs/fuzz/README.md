# raw_packet_proofs fuzz

cargo-fuzz targets for nonos_raw_packet, the packet readers and admit rule of net.raw
([`Cargo.toml:5`](Cargo.toml#L5 "nonos_raw_packet"),
[`Cargo.toml:19`](Cargo.toml#L19 "nonos_raw_packet")), checked in part against smoltcp, which
net.core runs ([`Cargo.toml:20`](Cargo.toml#L20 "smoltcp")); see [raw_packet_proofs](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`raw_ipv4_vs_smoltcp`](fuzz_targets/raw_ipv4_vs_smoltcp.rs#L34 "assert") | Whatever the IPv4 reader of net.raw accepts, smoltcp accepts with the same addresses, protocol and lengths; TCP and UDP checksums agree with smoltcp. | nightly ([list](../../../fuzz/targets.json#L183 "raw_ipv4_vs_smoltcp")) |
| [`raw_admit`](fuzz_targets/raw_admit.rs#L52 "assert") | The admit rule never panics; an admitted packet is from the lab card address, to a lab host, whole, and TCP, UDP or a non-error ICMP message. | nightly ([list](../../../fuzz/targets.json#L187 "raw_admit")) |
| [`raw_frame`](fuzz_targets/raw_frame.rs#L27 "assert") | Ethernet, ARP, IPv4 and ICMP readers never panic or read past the bytes; an accepted ARP packet writes back to exactly the bytes read. | nightly ([list](../../../fuzz/targets.json#L191 "raw_frame")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/raw_packet_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run raw_ipv4_vs_smoltcp
```

CI names each target in `fuzz/targets.json` as crate `userland/raw_packet_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-raw_packet_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`). `raw_admit_repair.rs` is a module of
`raw_admit`, not a target.

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
- The first comment lines of [`Cargo.toml:2`](Cargo.toml#L2 "mio") describe the mio readiness
  wire; they are copied from another crate and do not describe these targets.
