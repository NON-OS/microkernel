# capsule_driver_intel_display: contracts, authority, lifecycle and failures

This page covers what the capsule asks of the microkernel, the interface it
serves, the authority it holds, what it keeps, and how it runs and fails.

## Microkernel contract

The capsule declares `CAPSULE_REQUIRED_CAPS` 0xFB018 ([Capsule.mk](../Capsule.mk#L30 "CAPSULE_REQUIRED_CAPS")):
- IPC, for the wire and the lookup of `compositor` ([Capsule.mk](../Capsule.mk#L15-L16 "IPC"));
- Memory and GraphicsSurfaceCreate, for surface memory and its registration and sharing ([Capsule.mk](../Capsule.mk#L17-L18 "Memory"));
- GraphicsSurfaceMap (0x2000), because direct scanout attaches the buffer of a client its owner shared with the driver and
  lends it to the engine read only (`MkDmaImportSurface`, IOMMU-confined only) ([Capsule.mk](../Capsule.mk#L19-L21 "GraphicsSurfaceMap"),
  [`lend.rs:17-20`](../src/lend.rs#L17-L20 "surface"));
- DeviceEnum and Driver: the device list, the claim, and PCI config reads and writes of Command, with GGC at 0x50 read only
  ([Capsule.mk](../Capsule.mk#L22-L24 "DeviceEnum"));
- Mmio, for BAR0 uncached and for one write-combined window of the aperture (BAR2) while the picture of the firmware is read
  ([Capsule.mk](../Capsule.mk#L25 "Mmio"), [`maps.rs:17-19`](../src/setup/maps.rs#L17-L19 "MMIO"));
- Irq (0x40000), because a flip sleeps on its pipe vertical blank interrupt (its own function, MSI else INTx)
  ([Capsule.mk](../Capsule.mk#L26-L27 "Irq"), [`vblank.rs:17-19`](../src/vblank.rs#L17-L19 "function"));
- Dma (0x80000), for the two scanout surfaces of each output, high and write-combining ([Capsule.mk](../Capsule.mk#L28 "Dma"),
  [`dma_pair.rs:17-19`](../src/dma_pair.rs#L17-L19 "DMA")).

No Pio, Network or InputSource ([Capsule.mk](../Capsule.mk#L29 "Pio")). It runs inside its own IOMMU domain
([Capsule.mk](../Capsule.mk#L1-L3 "intel_display")). When its process ends, the kernel keeps the frames of its surfaces out of the
teardown ([`exit.rs:17-19`](../../../src/kernel_core/surface_registry/pin/exit.rs#L17-L19 "keep_at_exit")).

## Interface contract

NVGP v1 (`nonos_gfx_wire`) as `driver.intel_display0`, CAPS kind 7 ([`kind.rs:28`](../../nonos_gfx_wire/src/kind.rs#L28 "INTEL")), one
wire output per lit pipe, pipe A first, up to four ([`intel.rs:17-19`](../src/display/intel.rs#L17-L19 "engine"), [`intel.rs:39`](../src/display/intel.rs#L39 "MAX_HEADS")).
The scanout surfaces of each output live in its own window of the GGTT, stacked down from the
top, all of them above the surfaces of the firmware; an output that does not fit, or fails, is left as firmware lit it
([`take.rs:17-23`](../src/setup/take.rs#L17-L23 "Taking")). A window holds two surfaces of the largest mode its monitor offers,
64 entries for the cursor, and for direct scanout the band image and two client slots ([`take_plan.rs:63-66`](../src/setup/take_plan.rs#L63-L66 "Two")).

On Gen9, an output firmware lit over DisplayPort or HDMI through a pipe transcoder is a list device (MODE_SET,
no MODE_RANGE); eDP keeps the mode of its panel and DVI is not driven ([`modeset.rs:17-22`](../src/display/modeset.rs#L17-L22 "Gen9"),
[`describe.rs:17-19`](../src/display/describe.rs#L17-L19 "CAPS")). MODES are those of the monitor, the shown one marked current; without
mode setting, the shown mode alone, marked FROM_EDID when the monitor lists it ([`modes.rs:17-19`](../src/display/modes.rs#L17-L19 "MODES")).
A MODE_SET maps and fills two new surfaces from the new primary before anything goes dark, then lights them; any failure puts
the old mode back on the old surfaces ([`mode_set.rs:17-20`](../src/display/mode_set.rs#L17-L20 "MODE_SET")).

HW_CURSOR: a new shape is copied from the cursor slot of the primary into memory of its own, mapped once at the bottom of the
output window, and the cursor plane is shown at the pointer less its hot spot, or hidden ([`cursor.rs:17-21`](../src/display/cursor.rs#L17-L21 "CURSOR")).
DEVICE_READS is off because FLUSH copies ([`describe.rs:20`](../src/display/describe.rs#L20 "DEVICE_READS")). The EDID of the monitor
is read over the AUX channel for DisplayPort and eDP, over GMBUS for HDMI and DVI ([`monitor_read.rs:17-19`](../src/display/monitor_read.rs#L17-L19 "EDID")).

STATE reports a hung flip or an underrun as LOST after putting the plane back, a lost DisplayPort link as LOST after training it
again, and a stopped transcoder as LOST, not scanning out ([`health.rs:17-21`](../src/display/health.rs#L17-L21 "STATE")). The link is read
over AUX on each STATE ([`link_keep.rs:17-21`](../src/display/link_keep.rs#L17-L21 "Link")). The service is port 4574, replies on 4575
([Capsule.mk](../Capsule.mk#L13-L14 "CAPSULE_SERVICE_ENDPOINT")).

## Authority

The kernel spawns it with IPC, Memory, GraphicsSurfaceCreate, GraphicsSurfaceMap, DeviceEnum, Driver, Mmio, Irq and Dma (0xFB018),
and Debug on a `capsule-serial-debug` build ([Capsule.mk](../Capsule.mk#L31-L33 "Debug")). Its broker scope row (`INTEL_GFX`)
lets it claim only an Intel function of display class, VGA or other display
([`scope_rows.rs:70-73`](../../../src/hardware/broker/scope_rows.rs#L70-L73 "INTEL_GFX")), pinned in
[`display_rows.rs:33`](../../kernel_proofs/src/driver_scope/display_rows.rs#L33 "it_takes_intel_graphics_as_vga_or_other_display").

## Privacy and persistence

Pixels pass through: FLUSH copies rectangles into a surface ([`copy.rs:17-19`](../src/display/copy.rs#L17-L19 "Rectangles")).

## Runtime lifecycle

Claim (MkDeviceClaim) and turn on bus mastering ([`claim.rs:17-18`](../src/setup/claim.rs#L17-L18 "claim")), map BAR0, read GGC for the size of the
GGTT ([`ggtt_range.rs:17-22`](../src/engine/ggtt_range.rs#L17-L22 "GGTT")), switch DC5 and DC6 off where there are DC states
([`dc.rs:17-22`](../src/engine/dc.rs#L17-L22 "DC")), read what firmware lit, read only ([`takeover.rs:17-19`](../src/engine/takeover.rs#L17-L19 "firmware")),
then take the outputs over ([`sequence.rs:17-20`](../src/setup/sequence.rs#L17-L20 "bring")). The picture of the firmware is copied into
both surfaces through the aperture before the plane moves to them ([`firmware.rs:17-22`](../src/setup/firmware.rs#L17-L22 "Firmware")). Each
FLUSH copies into the back surface, flips at the vertical blank, and copies the same rectangles into the new back
([`wire.rs:17-22`](../src/display/wire.rs#L17-L22 "nonos_gfx_serve")). `Scanout::stop` puts the plane of the firmware back and latches it before the
GGTT entries of the driver are removed ([`scanout_stop.rs:17-20`](../src/engine/scanout_stop.rs#L17-L20 "Handing")); the serve loop does
not return ([`serve.rs:43`](../src/serve.rs#L43 "loop")).

## Failure model

Every engine step checks before it writes, so a refusal leaves the display as it was ([`sequence.rs:19-20`](../src/setup/sequence.rs#L19-L20 "Every")):
a tiled or rotated firmware plane ([`plane_read.rs:67`](../src/engine/plane_read.rs#L67 "Linear")), a timing with sync outside its
blanking ([`timing.rs:34`](../src/engine/timing.rs#L34 "sync")). Every wait is on a deadline ([`wait.rs:17`](../src/engine/wait.rs#L17 "deadline"));
a flip waits until the new address is live ([`flip.rs:17-20`](../src/engine/flip.rs#L17-L20 "Flipping")). A machine whose id is not in the
tables is not taken ([`ids.rs:17-19`](../src/ids.rs#L17-L19 "Which"), [`discover.rs:17-20`](../src/discover.rs#L17-L20 "Intel")).
