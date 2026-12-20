# capsule_driver_intel_display: surface, wire, state and release

This page covers what the capsule implements today, its wire format and
state, the rules it runs by, its release target, evidence and checklist,
what it does not do, and how it is verified.

## Current implemented surface

`src/display`: `Intel` (the `nonos_gfx_serve::Display`), `Frames`, `copy`,
`red_first`, `Monitor` and `panel_of` (the monitor EDID), `Modeset`,
`pick` and `matching` (timings), `Intel::change_mode`, `Intel::show_cursor`,
`Brightness` (Gen9 eDP backlight PWM, a level out of firmware period), served with
F 12 bytes (BRIGHTNESS 3, SET_BRIGHTNESS 4, `brightness_wire`, `brightness_ops`) on
the same port: a frame shorter than the wire 20-byte header is a brightness
request; panels are named by output with the top bit set, levels are 1..=100
percent, and every request is taken from the compositor alone, the only process the kernel
lets reach a display driver, which relays the shell (`senders.rs`). An external
the brightness of monitor is its own, over DDC/CI (`src/ddc`, `display/ddc_bus.rs`): only on that
the bus of the output (GMBUS for HDMI and DVI, I2C over AUX for DisplayPort), only at address 0x37,
only once the capabilities string of the monitor has been read whole on the hot-plug polls, a
fragment a step and never waiting (`ddc/caps_fetch.rs`, `display/caps_poll.rs`), and only
for the controls it names among brightness, contrast, the input source (set only to an
input it lists) and the power mode (on or off, as listed), each reply checked for its
length, checksum and echo, paced 40 ms to a reply and 50 ms between messages, and a reading
kept a second. VCP 23 and SET_VCP 24 beside F 12 ops reach those controls (`vcp_wire.rs`); `engine::route`,
`engine::relight::{relight, buffer}`, `Scanout::rebase`, `ggtt_run::map_run`. The binary: `discover::find`, `setup::run`, `bar::Bar0`
(the engine `Mmio`), `clock::Uptime`, `frames::DmaFrames`, `serve::run`.
`src/engine`: `takeover::read_outputs`, `plane::program`, `flip::flip`,
`vblank::wait_vblank`, `cursor::set`, `ggtt::{map, unmap}`,
`ggtt_range::{entries, pick}`, `Scanout::{start, present, stop}`.
`engine::modeset` (Gen9 DP and HDMI), `engine::dc::dc_off`,
`engine::gen::{GEN7_5, GEN8, GEN9, GEN11, GEN12_3, GEN12}`, `ggtt_pte::Pte`.
`userland/capsule_driver_intel_display/src/ids.rs`: `family(vendor, device)` over the id tables; `Family::gen`.
`userland/capsule_driver_intel_display/src/dmc.rs`: `blob(family)`, `admit(family, bytes)` against the sealed
digests in `data/dmc_sealed.txt` (empty: no DMC loads, DC5 and DC6 stay
off).

## Wire format

```text
compositor --NVGP v1--> driver.intel_display0
                           | Mmio trait over BAR0
                           v
        transcoders, pipes, planes, cursor  +  GGTT -> IOVA pages
```

## State ownership

The engine owns the primary plane and cursor of each pipe it takes and the
GGTT runs it maps; it never writes a transcoder, DPLL, port or power well
in the takeover (unit 8 does mode setting).

## Operating rules

Register offsets and bits are cited to the PRM of the family (Skylake Volume
2c for most) in each file, or marked unverified. A DMC blob loads only when
its SHA-256 is sealed for its family. The code of No other driver is a source.

## Release target

A Gen9 laptop drives its panel at the mode of the firmware through this capsule,
without tearing while windows move, with a hardware cursor.

## Release evidence

`intel_display_proofs` passing; the boot of the project on a Gen9 laptop showing
`[DISPLAY] driver.intel_display0`.

## Release checklist

- [x] `Capsule.mk`, feature, mirror, scope row, inventory and spawn entries.
- [x] `driver.intel_display0` is in the kernel `DISPLAYS`, before bootfb.
- release keys for the slug `driver.intel_display`.
- Device ids checked against the published lists of Intel.
- Boot on Skylake, Kaby Lake, Coffee Lake and Comet Lake machines, then on
  Haswell, Broadwell, Ice Lake, Tiger Lake and Alder Lake machines at the mode of the firmware.
- the project choice of DMC blobs, sealed by digest.

## Explicit non-goals today

Mode setting beyond Gen9 (the combo and Type-C PHYs, Haswell WRPLLs),
Meteor Lake and Lunar Lake, several outputs on the wire (unit 10),
render acceleration, loading a DMC blob into the engine.

## Verification

```sh
cd userland/intel_display_proofs
RUST_TEST_THREADS=1 cargo test --release --config profile.release.overflow-checks=true
cargo clippy --release --all-targets -- -D warnings
```
