# usb_hub_proofs fuzz

cargo-fuzz targets for the replies a USB host sends the hub driver: the driver's wire call,
mounted by path ([`hub_wire.rs:26`](fuzz_targets/hub_wire.rs#L26 "wire.rs")), over the host
that [usb_hub_proofs](../README.md)'s libc stand-in answers with
([`Cargo.toml:31`](Cargo.toml#L31 "usb_hub_proofs_libc_shim")); and for the descriptors a hub
answers, read by [nonos_usb_hub](../../nonos_usb_hub/src/lib.rs) itself
([`Cargo.toml:32`](Cargo.toml#L32 "nonos_usb_hub")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`hub_wire`](fuzz_targets/hub_wire.rs#L34 "fuzz_target!(") | Nothing panics; [`call`](../../capsule_driver_usb_hub/src/wire.rs#L48 "pub fn call") refuses a reply too short, under another magic or naming a payload it does not hold ([`hub_wire.rs:43`](fuzz_targets/hub_wire.rs#L43 "is refused")), and hands back the reply's own data, never past its payload or the room it is put in ([`hub_wire.rs:46`](fuzz_targets/hub_wire.rs#L46 "never past the payload")). | nightly ([list](../../../fuzz/targets.json)) |
| [`usb_hub_descriptors`](fuzz_targets/usb_hub_descriptors.rs#L59 "fuzz_target!(") | Any bytes as a hub class descriptor, read as a USB 2 hub's and a SuperSpeed hub's, as a configuration walked for the status change endpoint, and as a speed and bMaxPacketSize0: nothing panics or reads past the bytes; a hub descriptor is taken only with its type, a port and a length that holds DeviceRemovable, its ports capped at 15 and its power-on time never under 100 ms; a status endpoint is an interrupt IN endpoint of a hub interface of 1 to 1024 bytes with a polling interval and an endpoint record in the bytes; endpoint 0 has a size its speed allows, or none. | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The hub's port walk is not fuzzed here.
- `usb_hub_descriptors` run for 300 s on 2026-12-24, about 91 million inputs, no failure. Two
  planted faults, the bound on a record's length taken out of the status endpoint walk and the
  DeviceRemovable length check taken out of the hub descriptor read, each failed within 2 s.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/usb_hub_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run hub_wire -- -max_total_time=1800
cargo +nightly-2026-01-16 fuzz run usb_hub_descriptors -- -max_total_time=1800
```
