# smbus_proofs fuzz

A cargo-fuzz target for the transfers a client asks the SMBus driver for, through the driver
source that [smbus_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "smbus_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`smbus_request`](fuzz_targets/smbus_request.rs#L27 "fuzz_target!(") | Nothing panics; a transfer [`parse`](../../capsule_driver_smbus/src/xfer/request.rs#L40 "pub fn parse") takes names a 7-bit address ([`smbus_request.rs:29`](fuzz_targets/smbus_request.rs#L29 "a 7-bit address")) and carries exactly the bytes its kind and length call for, the client's own, none for a read and 1 to 32 for a block ([`smbus_request.rs:39`](fuzz_targets/smbus_request.rs#L39 "what its kind calls for")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The host controller's registers and the transfer engine are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/smbus_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run smbus_request -- -max_total_time=1800
```
