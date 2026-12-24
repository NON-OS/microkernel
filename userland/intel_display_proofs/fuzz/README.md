# intel_display_proofs fuzz

A cargo-fuzz target for the bytes a monitor answers the Intel display driver with over DDC/CI,
through the driver source that [intel_display_proofs](../README.md) mounts by path
([`Cargo.toml:31`](Cargo.toml#L31 "intel_display_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`ddc_reply`](fuzz_targets/ddc_reply.rs#L83 "fuzz_target!(") | Nothing panics; a capabilities string [`Caps::parse`](../../capsule_driver_intel_display/src/ddc/caps.rs#L58 "pub fn parse") takes reads back the same once written as a vcp list ([`ddc_reply.rs:60`](fuzz_targets/ddc_reply.rs#L60 "written back, read back")), and a code with values is a code listed ([`ddc_reply.rs:57`](fuzz_targets/ddc_reply.rs#L57 "a code not listed")); a capabilities reply [`fragment`](../../capsule_driver_intel_display/src/ddc/caps_frame.rs#L46 "pub fn fragment") takes gives only the string its framing holds ([`ddc_reply.rs:71`](fuzz_targets/ddc_reply.rs#L71 "assert_eq!(f, &r")); and a VCP reply [`parse`](../../capsule_driver_intel_display/src/ddc/reply.rs#L36 "pub fn parse") takes gives the values of a whole, checked reply to the control asked ([`ddc_reply.rs:78`](fuzz_targets/ddc_reply.rs#L78 "assert_eq!(got.max")). | nightly ([list](../../../fuzz/targets.json)) |
| [`mode_pick`](fuzz_targets/mode_pick.rs#L70 "fuzz_target!(") | Any bytes as a monitor's EDID, its header and checksums sealed by the first byte, through the timing a MODE_SET lights: the driver's own [`pick`](../../capsule_driver_intel_display/src/display/timing_pick.rs#L26 "pub fn pick") and [`matching`](../../capsule_driver_intel_display/src/display/timing_pick.rs#L47 "pub fn matching") over the EDID's timings, each made whole by nonos_modes [`resolve`](../../nonos_modes/src/resolve.rs#L41 "pub fn resolve"). Nothing panics; a timing picked for a size is progressive and of exactly that size ([`mode_pick.rs:98`](fuzz_targets/mode_pick.rs#L98 "another size")); it is the preferred timing of that size where one resolves, else the one nearest 60 Hz ([`mode_pick.rs:99`](fuzz_targets/mode_pick.rs#L99 "not the nearest")); `matching` finds it again by its actives and totals, so a mode set can put it back ([`mode_pick.rs:100`](fuzz_targets/mode_pick.rs#L100 "not found again")); and a timing made from a size alone keeps its sync inside its blanking and has a clock ([`made_whole`](fuzz_targets/mode_pick.rs#L64 "fn made_whole")). | nightly ([list](../../../fuzz/targets.json)) |

## Limits

- Run for 300 s on 2026-12-23, about 37 million inputs, no failure. With a VCP reply taken whatever
  control it echoes as a planted fault, it failed within 6 s.
- `mode_pick` ran 300 s on a machine with 4 cores, 1,335,806 inputs, no failure. With `pick`
  taking an interlaced timing, `pick` taking the timing farthest from 60 Hz, or `matching` keying on
  the active lines in place of the total, it failed within 5 s each. Whether the monitor lights the
  timing, and the undo when it does not, are the host tests' (`../src/tests/deaths/mode_deaths.rs`,
  `../src/tests/plug/back_tests.rs`), not this target's.
- The I2C bus, the pacing of requests and the engine are not fuzzed here.
- No seed script and no committed corpus. `.gitignore` keeps `corpus/` out of the tree.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/intel_display_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run ddc_reply -- -max_total_time=1800
```
