# storvsc_proofs fuzz

A cargo-fuzz target for the completions a Hyper-V storage host sends storvsc, through the driver
source that [storvsc_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "storvsc_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`storvsc_reply`](fuzz_targets/storvsc_reply.rs#L29 "fuzz_target!(") | Nothing panics; for any command and length, [`outcome`](../../capsule_driver_storvsc/src/vstor.rs#L117 "pub fn outcome") reads a completion only from a whole packet, never reports more moved than was asked ([`storvsc_reply.rs:36`](fuzz_targets/storvsc_reply.rs#L36 "never more moved")), and hands back sense that is the host's own bytes within a sense buffer's bound ([`storvsc_reply.rs:38`](fuzz_targets/storvsc_reply.rs#L38 "the host's own sense")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The VMBus ring, the VSP handshake and the SCSI layer above are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/storvsc_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run storvsc_reply -- -max_total_time=1800
```
