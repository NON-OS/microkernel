# rtl8153_proofs fuzz

A cargo-fuzz target for the bulk transfers the RTL8153 sends its driver, through the driver source
that [rtl8153_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "rtl8153_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`rtl8153_rx`](fuzz_targets/rtl8153_rx.rs#L28 "fuzz_target!(") | Nothing panics; walked with [`rx::next`](../../capsule_driver_rtl8153/src/rtl/rx.rs#L48 "pub fn next") as the driver walks it, every frame in a transfer lies inside it past its descriptor and is an Ethernet frame without its FCS ([`rtl8153_rx.rs:35`](fuzz_targets/rtl8153_rx.rs#L35 "a frame lies inside")), and each step moves on to an 8-byte boundary, so the walk always ends ([`rtl8153_rx.rs:38`](fuzz_targets/rtl8153_rx.rs#L38 "8-byte boundary")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The register setup, the link watch and the send path are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/rtl8153_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run rtl8153_rx -- -max_total_time=1800
```
