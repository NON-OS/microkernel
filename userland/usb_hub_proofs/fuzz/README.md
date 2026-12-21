# usb_hub_proofs fuzz

A cargo-fuzz target for the replies a USB host sends the hub driver: the driver's wire call,
mounted by path ([`hub_wire.rs:26`](fuzz_targets/hub_wire.rs#L26 "wire.rs")), over the host
that [usb_hub_proofs](../README.md)'s libc stand-in answers with
([`Cargo.toml:31`](Cargo.toml#L31 "usb_hub_proofs_libc_shim")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`hub_wire`](fuzz_targets/hub_wire.rs#L34 "fuzz_target!(") | Nothing panics; [`call`](../../capsule_driver_usb_hub/src/wire.rs#L48 "pub fn call") refuses a reply too short, under another magic or naming a payload it does not hold ([`hub_wire.rs:43`](fuzz_targets/hub_wire.rs#L43 "is refused")), and hands back the reply's own data, never past its payload or the room it is put in ([`hub_wire.rs:46`](fuzz_targets/hub_wire.rs#L46 "never past the payload")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The hub's port walk and the descriptors it reads are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/usb_hub_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run hub_wire -- -max_total_time=1800
```
