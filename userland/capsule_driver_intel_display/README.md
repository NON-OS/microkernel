# capsule_driver_intel_display

Status: wired and signed, in its own `microkernel-driver-intel-display`
profile; its certificate, manifest and trailer are in
`nonos-data/trust/capsules`. The kernel mirror
(`src/hardware/intel_display_capsule`) embeds it under
`nonos-capsule-driver-intel-display` and spawns it where the inventory sees
an Intel graphics function. It stays out of `microkernel-full-gui` (the
image `make` builds) until it boots on real Intel hardware, and is listed
in `scripts/baselines/display_profiles.txt` until then.

## Role

Intel display engine capsule. It takes over the mode of the firmware on Haswell
(Gen7.5), Broadwell (Gen8), Skylake to Comet Lake (Gen9), Ice Lake (Gen11) and Tiger Lake to
Raptor Lake (Gen12, with Alder Lake P and Raptor Lake P display 13), and
sets modes on Gen9. The library of the crate is the engine with no kernel
calls in it: `src/engine` (takeover, plane programming, vblank flips, the
cursor plane, the GGTT, and the mode setting of Gen9: power wells, DPLLs, DDIs,
DisplayPort and HDMI, eDP power and backlight, watermarks), `src/dp`
(DisplayPort over AUX), `src/family.rs` with one id file per generation in
`data/`, `src/dmc.rs` (the DMC firmware seal) and `src/display` (the engine
as a display-wire device). The binary (`src/main.rs`, `src/setup`) claims
the function, maps BAR0, scans out of two DMA-granted surfaces and serves
the display wire. `intel_display_proofs` runs the library against a register-level
model of the Gen9 display engine.

## Parts

- [The microkernel and interface contracts, authority, privacy, lifecycle and failures](docs/contract.md)
- [The implemented surface, wire format, state, operating rules, release and verification](docs/release.md)
