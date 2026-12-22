# rtsx_proofs fuzz

A cargo-fuzz target for the bytes the Realtek card reader and the clients of its driver hand the
rtsx driver, through the driver source that [rtsx_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "rtsx_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`rtsx_wire`](fuzz_targets/rtsx_wire.rs#L67 "fuzz_target!(") | Nothing panics; a command response [`parse`](../../capsule_driver_rtsx/src/wire/response.rs#L42 "pub fn parse(") takes is whole, with its start bits clear and, when the command checks it, its CRC7 good ([`rtsx_wire.rs:46`](fuzz_targets/rtsx_wire.rs#L46 "a CRC7 error taken")), its words the bytes the chip wrote; a READ or WRITE range [`parse_rw`](../../capsule_driver_rtsx/src/protocol/rw.rs#L35 "pub fn parse_rw") takes comes from a body of exactly its length, is one to the most blocks and lies inside the card ([`rtsx_wire.rs:62`](fuzz_targets/rtsx_wire.rs#L62 "a range past the card")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The chip's registers, the command buffer and the transfers are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/rtsx_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run rtsx_wire -- -max_total_time=1800
```
