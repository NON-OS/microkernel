# capsule_driver_intel_display

Status: wired and signed, in its own `microkernel-driver-intel-display` profile
([`Cargo.toml:820-824`](../../Cargo.toml#L820-L824 "microkernel")); its certificate, manifest
and trailer are in `nonos-data/trust/capsules`
([driver_intel_display.manifest.bin](../../nonos-data/trust/capsules/driver_intel_display.manifest.bin)).
The kernel mirror (`src/hardware/intel_display_capsule`,
[Capsule.mk](Capsule.mk#L34 "CAPSULE_KERNEL_MIRROR")) embeds it under
`nonos-capsule-driver-intel-display` and spawns it where the inventory sees an Intel graphics
function ([`drivers_native_display.rs:20-31`](../../src/userspace/init/spawn_plan/drivers_native_display.rs#L20-L31 "nonos")).
No other profile in `Cargo.toml` names that feature, so it stays out of `microkernel-full-gui`
(the image `make` builds), and it is listed in `scripts/baselines/display_profiles.txt`
([display_profiles.txt](../../scripts/baselines/display_profiles.txt#L1 "intel_display0"),
checked by [`check_display_profiles.py:29`](../../scripts/check_display_profiles.py#L29 "BASELINE")).

## Role

Intel display engine capsule. It takes over the mode of the firmware on Haswell (Gen7.5),
Broadwell (Gen8), Skylake to Comet Lake (Gen9), Ice Lake (Gen11), Rocket Lake, and Tiger Lake
to Raptor Lake (Gen12, with Alder Lake P and Raptor Lake P display 13), and sets modes on Gen9
alone ([`family.rs:23-74`](src/family.rs#L23-L74 "Family")). The library of the crate is the
engine with no kernel calls in it ([`lib.rs:17-19`](src/lib.rs#L17-L19 "kernel")): `src/engine`
(takeover, plane programming, vblank flips, the cursor plane, the GGTT, and the mode setting of
Gen9: power wells, DPLLs, DDIs, DisplayPort and HDMI, eDP power and backlight, watermarks;
[`takeover.rs`](src/engine/takeover.rs), [`flip.rs`](src/engine/flip.rs),
[`ggtt.rs`](src/engine/ggtt.rs), [`dpll.rs`](src/engine/dpll.rs), [`pps.rs`](src/engine/pps.rs),
[`wm.rs`](src/engine/wm.rs)), `src/dp` (DisplayPort over AUX,
[`aux_channel.rs`](src/dp/aux_channel.rs)), `src/family.rs` with one id file per generation in
`data/` ([gen9_ids.txt](data/gen9_ids.txt)), `src/dmc.rs` (the DMC firmware seal, empty, so no
DMC is loaded, [`dmc.rs:17-22`](src/dmc.rs#L17-L22 "DMC")) and `src/display` (the engine as a
display-wire device, [`mod.rs`](src/display/mod.rs)). The binary (`src/main.rs`, `src/setup`)
claims the function ([`claim.rs:17`](src/setup/claim.rs#L17 "claim")), maps BAR0
([`maps.rs:17`](src/setup/maps.rs#L17 "BAR0")), scans out of two DMA-granted surfaces
([`dma_pair.rs:17`](src/dma_pair.rs#L17 "DMA")) and serves the display wire.
`intel_display_proofs` runs the library against a model of the engine written from the same
PRM registers ([`lib.rs:17-19`](../intel_display_proofs/src/lib.rs#L17-L19 "model")).

## Parts

- [The microkernel and interface contracts, authority, privacy, lifecycle and failures](docs/contract.md)
- [The implemented surface, wire format, state, operating rules, release and verification](docs/release.md)
