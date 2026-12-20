# capsule_driver_bootfb: contracts, lifecycle and failures

What the capsule asks of the microkernel, the interface it serves, its
authority, what it keeps, how it runs and how it fails.

## Microkernel contract

The promoted capsule declares `CAPSULE_REQUIRED_CAPS` with section 12
VRAM display mask (0x39018), no Dma (nothing reads guest memory but the
CPU), never Irq, Network or InputSource. It uses brokered `MkDeviceList` to
find the record of the boot framebuffer, `MkDeviceClaim`, and `MkMmioMap` with
`MK_MMIO_MAP_WC` for the range of the framebuffer.

## Interface contract

Planned: NVGP v1 as `driver.bootfb0`, CAPS kind 6, one output, no flags (no
MODE_SET, no HW_CURSOR), its one mode listed as preferred, current and
from the device. It is last in `DISPLAYS`: native drivers and the
paravirtual ones come first.

## Authority

None granted: nothing spawns this capsule yet.

## Privacy and persistence

Pixels pass through; nothing is read back or persisted.

## Runtime lifecycle

Planned: claim the framebuffer record, map it write-combined, serve the
wire; on exit the present path of the kernel takes the framebuffer back.

## Failure model

A framebuffer that is not 32-bit blue-first or red-first, a mapping too
small for its mode, or a stride shorter than a line is refused at
mapping: the compositor keeps its GOP path. FLUSH rectangles outside the
mode are refused by the server before any copy.

A GPU driver taking the scanout: the kernel ends bootfb
claim and points its mapping at a zeroed sink page, without a fault. bootfb
asks `mk_boot_framebuffer` on every wake (at least every 500 ms) and before
every frame; any answer but its 24 bytes means the scanout is gone for the
boot. Then it draws nothing more (FLUSH and MODE_SET answer ENXIO), STATE
answers LOST and dark, the claim is released once (-ENODEV ignored), the
compositor is told once with OUTPUT_NOTICE LEAVING, and the old mapping is
never unmapped, re-mapped or claimed again (`loss.rs`, `libc_scanout.rs`).
It stays up answering LOST. A claim refused at start (-EPERM, final for the
boot) is one line and an exit (`start.rs`).
