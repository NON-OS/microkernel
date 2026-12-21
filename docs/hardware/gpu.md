# GPUs: what NONOS drives today, and what comes next

What NONOS does today on the GPUs people own, and which vendor documents a native driver
would rest on. Nothing on this page has been booted on real hardware.

## What happens on any GPU today

The standard image builds `microkernel-full-gui` ([`tools/nix/config.nix:114`](../../tools/nix/config.nix#L114 "kernel")), and so does the make target
`nonos-mk-zerostate` ([`mk/20-build.mk:1666`](../../mk/20-build.mk#L1666 "zerostate")). That
image carries no native driver for a real GPU: `nonos-capsule-driver-intel-display`
is held out of it ([`scripts/baselines/display_profiles.txt:1`](../../scripts/baselines/display_profiles.txt#L1 "nonos-capsule-driver-intel-display")), `capsule_driver_bootfb`
has no feature in Cargo.toml and so is in no image, and `nonos-capsule-driver-bga`
([`Cargo.toml:1291`](../../Cargo.toml#L1291 "nonos-capsule-driver-bga")), which it does carry since 27 October
2026, drives only the Bochs and QEMU virtual display (1234:1111, [`userland/capsule_driver_bga/src/constants.rs:25`](../../userland/capsule_driver_bga/src/constants.rs#L25 "DEVICE_BGA")).
So on every real machine the desktop takes one of two paths:

1. **Firmware framebuffer.** The loader picks a linear 32-bit mode from the UEFI GOP,
   the kernel maps it, and the compositor presents through `MkSurfacePresent`
   ([`src/syscall/contract/cap_table/mk_surface.rs:31`](../../src/syscall/contract/cap_table/mk_surface.rs#L31 "MkSurfacePresent"))
   ([Display](../drivers/display-paths.md#the-gop-framebuffer)). Every GPU whose UEFI
   firmware offers such a mode gets a desktop at that one mode. There is no mode change
   after boot, no second monitor, no hardware cursor, no vblank and no acceleration.
2. **No picture.** A GPU whose option ROM carries no UEFI GOP driver, or whose GOP
   offers only PixelBltOnly or modes that are not 32 bits a pixel, leaves no framebuffer
   ([`nonos-bootloader/src/display/gop/mode.rs:23`](../../nonos-bootloader/src/display/gop/mode.rs#L23 "linear_bgr")). The kernel
   logs `[FB] not mapped:` and the desktop has no display ([`src/kernel_core/init/framebuffer/report.rs:23`](../../src/kernel_core/init/framebuffer/report.rs#L23 "Line")). NONOS has no legacy BIOS
   path ([Requirements](../install/requirements.md)), so a VBIOS-only card cannot help.

The inventory sorts display functions by vendor ([`src/hardware/inventory/classify_display.rs:24`](../../src/hardware/inventory/classify_display.rs#L24 "classify_display")).
Intel go to `driver_intel_display` where the image has it ([`src/hardware/inventory/driver.rs:59`](../../src/hardware/inventory/driver.rs#L59 "driver_intel_display")); AMD and NVIDIA are
enumerate-only ([`src/hardware/inventory/support.rs:46`](../../src/hardware/inventory/support.rs#L46 "DisplayNativeAmd")), and the missing part is named `native display driver: firmware
framebuffer only` ([`src/hardware/inventory/missing.rs:28`](../../src/hardware/inventory/missing.rs#L28 "native")).

## Summary by family

"Takeover": the native driver serves the mode of the firmware with flips, a hardware cursor and
hot plug; "mode set": it can change the mode too. The Intel profile is
`microkernel-driver-intel-display` ([`Cargo.toml:820`](../../Cargo.toml#L820 "microkernel-driver-intel-display")), which no release ships yet.

| Family | Shipped image | Intel profile | Vendor display documents | Page |
|---|---|---|---|---|
| Intel Haswell, Broadwell | GOP | takeover | public PRM | [Intel](gpu-intel.md) |
| Intel Gen9 (Skylake to Comet Lake) | GOP | mode set | public PRM | [Intel](gpu-intel.md) |
| Intel Gen11 (Ice Lake) | GOP | takeover | public PRM | [Intel](gpu-intel.md) |
| Intel Gen12 (Tiger Lake, Rocket Lake) | GOP | takeover | public PRM | [Intel](gpu-intel.md) |
| Intel Alder Lake, Raptor Lake | GOP | takeover | none published | [Intel](gpu-intel.md) |
| Intel Meteor Lake, Arrow Lake, Lunar Lake | GOP | GOP | none published | [Intel](gpu-intel.md) |
| Intel Arc A (DG2), Iris Xe MAX (DG1) | GOP | GOP | public PRM | [Intel](gpu-intel.md) |
| Intel Arc B (Battlemage) | GOP | GOP | none published | [Intel](gpu-intel.md) |
| AMD R5xx, R6xx (2006 to 2008) | GOP or none | GOP or none | public RRG | [AMD](gpu-amd.md) |
| AMD from R7xx, every Ryzen APU | GOP or none | GOP or none | none published | [AMD](gpu-amd.md) |
| NVIDIA, every generation | GOP or none | GOP or none | partly public | [NVIDIA](gpu-nvidia.md) |

"GOP or none": some cards of the family shipped option ROMs without a UEFI GOP driver,
and NONOS shows nothing on those; [Reporting a machine](report.md) says how to report one.

## Machines with two GPUs

A laptop with an Intel iGPU and an AMD or NVIDIA dGPU usually wires the panel to the
iGPU, and its GOP is then that of the iGPU. The loader takes the GOP on the handle that carries
the firmware console first ([`nonos-bootloader/src/display/gop/order.rs:27`](../../nonos-bootloader/src/display/gop/order.rs#L27 "console_order")), so the
desktop appears where the firmware drew its own screen. The Intel capsule takes the
first Intel function its id files list
([`userland/capsule_driver_intel_display/src/discover.rs:47`](../../userland/capsule_driver_intel_display/src/discover.rs#L47 "find_map")). Outputs wired only to the
dGPU (often HDMI on gaming laptops) stay dark.

On aarch64 the kernel takes a device-tree `simple-framebuffer` node
([`src/arch/fdt/find/framebuffer/find.rs:27`](../../src/arch/fdt/find/framebuffer/find.rs#L27 "NEEDLES")); no Arm SoC GPU has a native driver.

## Where this goes next

The GPU work goes in this order, as the documents allow:

- Intel Gen11 and Gen12 mode setting from the public Tiger Lake and Ice Lake PRMs;
- AMD only once it is decided how a register source may be used, since AMD has
  published none for current parts;
- NVIDIA on the firmware framebuffer, made solid, with native support costed honestly;
- a design for GPU compute under the IOMMU, Intel Xe first.

Of the first item, the Intel display driver is written and signed, and stays out of the default image until it boots on real Intel hardware ([Features left off](../build/feature-inventory-off.md)).
