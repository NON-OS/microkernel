# Broker: The boot framebuffer

Part of [Broker](broker.md).

## The boot framebuffer

The framebuffer the kernel adopted at boot (`init_framebuffer`, [`src/kernel_core/init/framebuffer/init.rs:30`](../../src/kernel_core/init/framebuffer/init.rs#L30 "init_framebuffer"): the GOP
framebuffer of the loader on x86) is one record on the firmware bus: `BUS_KIND_FIRMWARE`,
device `0x0001`, class display ([`src/hardware/broker/bootfb/register.rs:53-57`](../../src/hardware/broker/bootfb/register.rs#L53-L57 "BusKind"), [`src/hardware/broker/claim/hold_rule.rs:33`](../../src/hardware/broker/claim/hold_rule.rs#L33 "FIRMWARE_BOOT_FRAMEBUFFER")). Bar 0 is the
window from the page the first pixel lies in to the end of the last row ([`src/hardware/broker/bootfb/rule.rs:28-35`](../../src/hardware/broker/bootfb/rule.rs#L28-L35 "window")),
`BAR_KIND_MMIO` and `BAR_FLAG_PREFETCH`, and its `aux` is the
offset of the first pixel into that page ([`src/hardware/broker/bootfb/register.rs:53`](../../src/hardware/broker/bootfb/register.rs#L53 "aux")); `MkMmioMap` with `MK_MMIO_MAP_WC` maps it with whatever
type the mapping of the kernel itself has ([`src/hardware/broker/mmio/memory_type.rs:62`](../../src/hardware/broker/mmio/memory_type.rs#L62 "Mapped")). Only the process serving `driver.bootfb0` may
claim it (`hold_for_firmware`, [`src/hardware/broker/claim/hold_rule.rs:66-71`](../../src/hardware/broker/claim/hold_rule.rs#L66-L71 "hold_for_firmware")), since
whoever holds it can read the screen. `MkBootFramebuffer` answers the holder
with six little-endian u32s, 24 bytes: width, height, row pitch in bytes, the
pixel format of the loader (0 RGB, 1 BGR, 2 RGBX, 3 BGRX, 4 XRGB2101010), the offset of the first pixel, and the
size of the panel in millimetres (width low 16 bits, height high 16, 0 when unknown)
([`src/hardware/broker/bootfb/rule.rs:38-59`](../../src/hardware/broker/bootfb/rule.rs#L38-L59 "Geometry"); [`src/syscall/microkernel/boot_framebuffer.rs:30`](../../src/syscall/microkernel/boot_framebuffer.rs#L30 "sys_boot_framebuffer")).
While the claim is held the kernel draws nothing on the framebuffer:
`MkSurfacePresent` answers `EBUSY`, and the heartbeat and boot log are silent;
the stop and panic screens still draw ([`src/kernel_core/init/framebuffer/held.rs:17-20`](../../src/kernel_core/init/framebuffer/held.rs#L17-L20 "drawable")). Releasing the claim, or the
exit of the holder, gives it back to the kernel ([`src/hardware/broker/bootfb/hold.rs:46-49`](../../src/hardware/broker/bootfb/hold.rs#L46-L49 "released"), [`src/hardware/broker/table/boot_fb_rule.rs:21`](../../src/hardware/broker/table/boot_fb_rule.rs#L21 "EBUSY")).

A claim of a function whose memory holds the framebuffer takes its scanout for
the rest of the boot. The function is found once at boot: a record with a
memory BAR sharing a page with the framebuffer, or, when no BAR holds it, the
one display-class PCI function if there is exactly one; with two or more and
none holding it, no claim takes it, and the boot log says which applies
([`src/hardware/broker/bootfb/cover.rs:42-63`](../../src/hardware/broker/bootfb/cover.rs#L42-L63 "find")). Such a
claim stops the kernel drawing before it is made ready. If `driver.bootfb0`
holds the framebuffer then, its claim is retired, every page of its mapping that
still shows the framebuffer is pointed at one zeroed kernel page (stores land
there unseen, loads read back what was written, nothing faults; [`src/hardware/broker/bootfb/sink.rs:17-21`](../../src/hardware/broker/bootfb/sink.rs#L17-L21 "zeroed")), and the claim
is released ([`src/hardware/broker/claim/scanout.rs:17-21`](../../src/hardware/broker/claim/scanout.rs#L17-L21 "retired")). The claim of the GPU is then made ready. From that moment
`MkBootFramebuffer` answers `ENODEV`, `MkMmioUnmap` of the old grant `EINVAL`,
`MkDeviceRelease` `ENODEV`, a new claim of the framebuffer `EPERM` (final; libc
retries only `EAGAIN`), and the kernel never draws on it again
(`MkSurfacePresent` answers `EBUSY`; [`src/hardware/broker/bootfb/info.rs:33-34`](../../src/hardware/broker/bootfb/info.rs#L33-L34 "surrendered"), [`src/hardware/broker/claim/enter.rs:59-60`](../../src/hardware/broker/claim/enter.rs#L59-L60 "surrendered"), [`userland/libc/src/broker/device.rs:42`](../../userland/libc/src/broker/device.rs#L42 "EAGAIN")). A covering claim that fails at its last
step gives the console back to the kernel ([`src/kernel_core/init/framebuffer/held.rs:21-23`](../../src/kernel_core/init/framebuffer/held.rs#L21-L23 "drawing again")). `MkDmaMap` against the
record of the framebuffer always answers `EINVAL` ([`src/hardware/broker/dma/map/validate.rs:74-76`](../../src/hardware/broker/dma/map/validate.rs#L74-L76 "is_boot_framebuffer")).
