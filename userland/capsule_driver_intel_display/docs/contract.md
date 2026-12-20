# capsule_driver_intel_display: contracts, authority, lifecycle and failures

This page covers what the capsule asks of the microkernel, the interface it
serves, the authority it holds, what it keeps, and how it runs and fails.

## Microkernel contract

The promoted capsule declares `CAPSULE_REQUIRED_CAPS` 0xFB018: section
12 VRAM mask 0x39018 plus Dma (0x80000), because the engine scans out of
granted memory, Irq (0x40000), because a flip sleeps on its pipe
vertical blank interrupt (`MkIrqBind` of its own function, MSI else INTx;
`MkIrqWait`, `MkIrqAck`), and GraphicsSurfaceMap (0x2000), because direct
scanout attaches the buffer of a client its owner shared with the driver and
lends it to the engine read only (`MkDmaImportSurface`, refused without an
IOMMU confining the device); no Pio, Network or InputSource. It uses brokered
`MkDeviceList`, `MkDeviceClaim`, `MkPciConfigRead` (Command, and GGC at
0x50), `MkPciConfigWrite` (Memory Space and Bus Master on), `MkMmioMap`
for BAR0 uncached and for one write-combined window of the aperture
(BAR2) while the picture of the firmware is read, `MkDmaMap` (high,
write-combining) for the two scanout surfaces, and surfaces through
`nonos_gfx_pool`, inside its own IOMMU domain with the graphics RMRR kept
mapped. The kernel must not free the scanout grants of a display function while
its engine may still read them (`keep_at_exit`, section 12).

## Interface contract

NVGP v1 (`nonos_gfx_wire`) as `driver.intel_display0`, CAPS kind 7, one
wire output per lit pipe, pipe A first (up to four). Each output
scanout surfaces live in its own window of the GGTT, stacked down from the
top with room for two surfaces of the largest mode its monitor offers plus
64 entries at the bottom of the window for the cursor image, all of them above
the surfaces of the firmware; an output that does not fit, or
fails, is left as firmware lit it. On Gen9, an output firmware lit over
DisplayPort or HDMI through a pipe transcoder is a list device (MODE_SET,
no MODE_RANGE): MODES are those of the monitor, and a MODE_SET maps and fills two
new surfaces from the new primary, darkens the output, relights its port at
the timing of the monitor (its own detail, or the DMT for a mode named by size
and rate), writes the plane buffer and watermarks, and rebases the plane;
any failure puts the old mode back on the untouched old surfaces. eDP,
DVI and the other generations keep the mode of the firmware (no MODE_SET).
HW_CURSOR: CURSOR with NEW_SHAPE copies the 64x64 ARGB slot after the frame
into a page run of its own, mapped once at the bottom of the output
window, and every CURSOR moves the cursor plane of the pipe to the position less
the hot spot, or turns it off when VISIBLE is clear. DEVICE_READS off
because FLUSH copies, `physical_mm`
from the EDID of the monitor (Gen9: read over the AUX channel of the lit port for
DisplayPort and eDP, over GMBUS for HDMI and DVI, the route found from the
transcoder DDI function), MODES the shown mode, marked FROM_EDID when the
monitor lists it. STATE reports a
hung flip or an underrun as LOST after putting the plane back, a
DisplayPort link that gave way (read over AUX on every STATE, since NONOS
takes no interrupts) as LOST after training it again at the mode shown,
and a stopped transcoder as LOST, not scanning out. The kernel registers
the service (port 4574, replies on 4575) when it spawns the capsule.

## Authority

The kernel spawns it with IPC, Memory, GraphicsSurfaceCreate,
GraphicsSurfaceMap, DeviceEnum, Driver, Mmio, Irq and Dma (0xFB018), and Debug on a `capsule-serial-debug`
build. Its broker scope row (`src/hardware/broker/scope_rows.rs`,
`INTEL_GFX`) lets it claim only an Intel function of display class, VGA
or other display (pinned in `kernel_proofs::driver_scope::display_rows`).

## Privacy and persistence

Pixels pass through; nothing is read back or persisted.

## Runtime lifecycle

Claim and turn on bus mastering, map BAR0, read GGC for the size of the GGTT,
switch DC5 and DC6 off (Gen9 on), read what firmware lit (no writes), map
two DMA surfaces, the picture of copy firmware into both through the aperture,
map them high in the GGTT clear of those of firmware, point the primary plane at
the first, then serve: each FLUSH copies into the back surface, flips at
the vertical blank, and copies the same rectangles into the new back.
`Scanout::stop` puts the plane of the firmware back and latches it before the
the GGTT entries of the driver are removed; the serving binary never stops, so the
the hold of kernel on the grants (above) covers its exit.

## Failure model

Every engine check runs before its first write, so a refusal leaves the
display as it was: a tiled or rotated firmware plane, a timing with sync
outside its blanking, a bad address or stride, a GGTT with no room. Every
wait is bounded by a clock deadline; a pipe that never blanks times out with
the old surface still shown. A machine whose id is not in the table stays
on the boot framebuffer.
