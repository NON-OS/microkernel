# capsule_driver_intel_display: surface, wire, state and release

This page covers what the capsule implements today, its wire format and
state, the rules it runs by, its release target, evidence and checklist,
what it does not do, and how it is verified.

## Current implemented surface

- `src/display`: `Intel`, the `nonos_gfx_serve::Display` ([`wire.rs:17-22`](../src/display/wire.rs#L17-L22 "nonos_gfx_serve")), with the
  monitor EDID, mode setting, the cursor and STATE described in [the contract](contract.md#interface-contract).
- Brightness: the Gen9 eDP backlight PWM, a level out of the period firmware set
  ([`brightness.rs:17-20`](../src/display/brightness.rs#L17-L20 "brightness")), served with F 12 bytes (BRIGHTNESS 3,
  SET_BRIGHTNESS 4, [`brightness_wire.rs:31-32`](../src/display/brightness_wire.rs#L31-L32 "OP_BRIGHTNESS")) on the same port: a frame
  shorter than the 20-byte wire header is a brightness request ([`serve.rs:18-19`](../src/serve.rs#L18-L19 "server")); panels are named by
  output with the top bit set ([`brightness_wire.rs:42`](../src/display/brightness_wire.rs#L42 "output")), levels are at most 100 percent
  ([`brightness_wire.rs:55`](../src/display/brightness_wire.rs#L55 "OP_SET_BRIGHTNESS")), and every request is taken from the compositor
  alone ([`senders.rs:17-20`](../src/senders.rs#L17-L20 "brightness")).
- An external monitor is asked over DDC/CI ([`brightness.rs:22-24`](../src/display/brightness.rs#L22-L24 "monitor")): only on the bus of
  its own output, only at the DDC/CI address, only for the controls the allowlist names, every reply checked for its length,
  checksum and echo ([`mod.rs:17-22`](../src/ddc/mod.rs#L17-L22 "DDC")), at address 0x37 ([`frame.rs:23`](../src/ddc/frame.rs#L23 "DDC_CI_ADDR")).
  No control is asked until the capabilities string of the monitor has come back whole, read a fragment a step on the hot-plug
  polls ([`caps_fetch.rs:17-24`](../src/ddc/caps_fetch.rs#L17-L24 "capabilities")). The controls are brightness, contrast, the input
  source (set only to an input it lists) and the power mode ([`vcp.rs:17-19`](../src/ddc/vcp.rs#L17-L19 "controls")). Messages are paced
  40 ms to a reply and 50 ms between messages, and a reading is kept a second ([`pace.rs:17-22`](../src/ddc/pace.rs#L17-L22 "DDC")). VCP 23
  and SET_VCP 24 reach those controls ([`vcp_wire.rs:34-35`](../src/display/vcp_wire.rs#L34-L35 "OP_VCP")).
- `src/engine`: the takeover read, plane, flip, cursor, GGTT and Gen9 DisplayPort and HDMI mode setting
  ([`modeset.rs:17-20`](../src/engine/modeset.rs#L17-L20 "Lighting")), and `engine::gen::{GEN7_5, GEN8, GEN9, GEN11, GEN12_3, GEN12}`
  ([`gen.rs:61-68`](../src/engine/gen.rs#L61-L68 "GEN7_5")).
- The device ids, one data file per generation ([`ids.rs:17-19`](../src/ids.rs#L17-L19 "Which")).
- DMC: `blob` and `admit` against the sealed digests in `data/dmc_sealed.txt`, which ships empty: no DMC loads and
  DC5 and DC6 stay off ([`dmc.rs:17-22`](../src/dmc.rs#L17-L22 "DMC"), [`dmc.rs:32`](../src/dmc.rs#L32 "blob")).

## Wire format

```text
compositor --NVGP v1--> driver.intel_display0
                           | Mmio trait over BAR0
                           v
        transcoders, pipes, planes, cursor  +  GGTT -> IOVA pages
```

The engine is code with no kernel calls in it, driven over its BAR0 mapping ([`lib.rs:17-19`](../src/lib.rs#L17-L19 "Intel"),
[`bar.rs:17-19`](../src/bar.rs#L17-L19 "Mmio")).

## State ownership

The engine owns the primary plane and cursor of each pipe it takes and the
GGTT runs it maps ([`head.rs:17-20`](../src/display/head.rs#L17-L20 "output")); the takeover only reads what firmware lit
([`takeover.rs:17-19`](../src/engine/takeover.rs#L17-L19 "firmware")). A MODE_SET writes the port, transcoder and DDI function of a
Gen9 output ([`modeset.rs:17-20`](../src/engine/modeset.rs#L17-L20 "Lighting")).

## Operating rules

Register offsets and bits are cited to the PRM of the family in each file, or marked unverified
([`ggtt_range.rs:17-21`](../src/engine/ggtt_range.rs#L17-L21 "GGTT")). A DMC blob loads only when its SHA-256 is sealed for its family
([`dmc.rs:17-19`](../src/dmc.rs#L17-L19 "DMC")).

## Release target

A Gen9 laptop drives its panel at the mode of the firmware through this capsule,
without tearing while windows move ([`wire.rs:20-22`](../src/display/wire.rs#L20-L22 "FLUSH")), with a hardware cursor
([`cursor.rs:21-22`](../src/display/cursor.rs#L21-L22 "engine")).

## Release evidence

`intel_display_proofs` passing ([Cargo.toml](../../intel_display_proofs/Cargo.toml#L10 "intel_display_proofs")); a boot on a Gen9 laptop.

## Release checklist

- [x] `Capsule.mk`, feature, mirror, scope row, inventory and spawn entries ([Capsule.mk](../Capsule.mk#L11 "CAPSULE_FEATURE"),
  [`scope_rows.rs:70`](../../../src/hardware/broker/scope_rows.rs#L70 "INTEL_GFX"), [`driver.rs:59`](../../../src/hardware/inventory/driver.rs#L59 "DisplayNativeIntel")).
- [x] `driver.intel_display0` is in the kernel `DISPLAYS`, before bootfb ([`displays.rs:34-38`](../../../src/services/registry/displays.rs#L34-L38 "firmware")).
- Release keys for the slug `driver.intel_display`.
- Device ids checked against the published lists of Intel.
- Boot on Skylake, Kaby Lake, Coffee Lake and Comet Lake machines, then on
  Haswell, Broadwell, Ice Lake, Tiger Lake and Alder Lake machines at the mode of the firmware.
- The project choice of DMC blobs, sealed by digest.

## Explicit non-goals today

Mode setting beyond Gen9 ([`modeset.rs:17-22`](../src/display/modeset.rs#L17-L22 "Gen9")), render acceleration, loading a DMC blob into the
engine ([`dmc.rs:19-22`](../src/dmc.rs#L19-L22 "data")).

## Verification

```sh
cd userland/intel_display_proofs
RUST_TEST_THREADS=1 cargo test --release --config profile.release.overflow-checks=true
cargo clippy --release --all-targets -- -D warnings
```

The test line is that of the proof crate ([README](../../intel_display_proofs/README.md#L40 "RUST_TEST_THREADS")).
