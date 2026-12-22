# wm_proofs fuzz

A cargo-fuzz target for the places the window manager gives a popup, through the window manager
source that [wm_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "wm_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`popup_place`](fuzz_targets/popup_place.rs#L33 "fuzz_target!(") | Nothing panics; a popup body [`decode`](../../capsule_wm/src/window/popup.rs#L47 "pub fn decode") takes, opened by [`open`](../../capsule_wm/src/window/popup.rs#L85 "pub fn open") over a parent anywhere on an output of any size, is placed by [`place`](../../capsule_wm/src/geometry/positioner.rs#L164 "pub fn place") on the output below the menubar's foot with a width and a height ([`popup_place.rs:55`](fuzz_targets/popup_place.rs#L55 "a popup has a size")), and its place on the parent is where it is drawn, held to an i32 ([`popup_place.rs:62`](fuzz_targets/popup_place.rs#L62 "held to an i32")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- The stack, focus and the request loop are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/wm_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run popup_place -- -max_total_time=1800
```
