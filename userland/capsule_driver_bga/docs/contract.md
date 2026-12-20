# capsule_driver_bga: contracts and authority

This page covers the microkernel contract, the interface contract,
authority, privacy and persistence, and the wire format.

## Microkernel contract

```text
  broker / kernel                          capsule driver.bga0
  MkDeviceList, MkDeviceClaim  -------->   discover, setup::run
  PCI command: Memory Space on, Bus Master off
  MkMmioMap BAR2 (EDID, DISPI), BAR0 -->   ID checked, the DISPI read of the firmware,
                                           VRAM zeroed, mode kept or set
  MkMmap, MkSurfaceRegister, Share ---->   primaries (nonos_gfx_pool)
  MkServiceRegister, MkIpcRecvFrom/Reply   the display wire, below
```

Discovery takes only an adapter whose register BAR (BAR2) is MMIO and at
least 0x608 bytes, so it reaches the extension block of QEMU; one reached only
through the 0x1CE/0x1CF ports is not served.

Service 4240, reply 4241 (`endpoint.4294967326`), as Capsule.mk declares
them and the kernel spawns it (4236 is that of driver.gpio0). Only the compositor
may send to it: the kernel holder table names it (C6). No Dma (the adapter
masters nothing), no Irq (it polls nothing either: every wire request is
answered at once), no Pio (the DISPI block is read at BAR2+0x500).

## Interface contract

The display wire as a single-output DISPI device (`kind` 2): CAPS
(MODE_SET | MODE_RANGE, 640x480 to 4096x4096, widths a multiple of 8, no
hardware cursor), MODES (the EDID modes that fit, and the one shown),
SURFACE, MODE_SET, FLUSH, STATE, RETIRE; CURSOR answers ENOSYS.
STATE checks DISPI still shows the mode (enabled, linear, 32 bits, its size,
from the start of video memory); if not, the mode is set again before the
answer and STATE says LOST with a new generation, so the compositor
repaints (`display/health.rs`).

## Authority

`CAPSULE_REQUIRED_CAPS` = 0x39018 (IPC, Memory, GraphicsSurfaceCreate,
DeviceEnum, Driver, Mmio), each bit named in Capsule.mk.
`CAPSULE_OPTIONAL_CAPS` = 0x100 (Debug). Spawned, it holds the adapter
claim, BAR0 (video memory, write-combining) and BAR2 (EDID and DISPI,
uncached).

## Privacy and persistence

It keeps nothing but the frame of the compositor in its primaries and video
memory. Nothing is logged per request, and nothing is stored.

## Wire format

```text
compositor -> driver.bga0 (port 4240): NVGP v1 frame -> reply frame
```
