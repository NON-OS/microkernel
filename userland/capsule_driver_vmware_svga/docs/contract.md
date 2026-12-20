# capsule_driver_vmware_svga: contracts, lifecycle and failures

What the capsule asks of the microkernel, the interface it serves, its
authority, what it keeps, how it runs and how it fails.

## Microkernel contract

- `MkDeviceList` finds the adapter: 15ad:0405 with an I/O BAR0 and memory
  BARs 1 (framebuffer) and 2 (FIFO), or 80ee:beef with the framebuffer in
  BAR0 and the ports in BAR1 (VBoxSVGA; VBoxVGA, with no port window, is
  left alone).
- `MkDeviceClaim`, then `MkPioGrant` on the port BAR for the index and value
  ports.
- `MkMmioMap` maps the FIFO (the size SVGA_REG_MEM_SIZE gives) and the
  framebuffer BAR from its start for as much as VRAM_SIZE holds, so a mode
  set finds its frame mapped.
- `MkMmap` and `MkSurfaceRegister`/`MkSurfaceShare` (through
  `nonos_gfx_pool`) make each primary in the memory of the capsule when the
  compositor asks for one; the framebuffer is never handed to another
  process.
- No `MkDmaMap`, no `MkIrqBind`.
- `MkIpcRecv` serves `service:4280:driver.vmware_svga0`; the kernel holds the
  endpoint to the compositor.

## Interface contract

The display wire (`nonos_gfx_wire`, section 12), the same server bga runs:

| Op | What the adapter does |
|---|---|
| `CAPS` | kind SVGA II, one output, MODE_SET with MODE_RANGE to MAX_WIDTH x MAX_HEIGHT, the budget VRAM holds, no cursor |
| `MODES` | the mode shown (preferred), then 1024x768, 800x600 and 640x480 where they fit |
| `STATE` | the mode; one lost (a guest reset) is set again and answered LOST |
| `SURFACE`, `FLUSH` | each rectangle copied into VRAM at BYTES_PER_LINE, then SVGA_CMD_UPDATE |
| `MODE_SET` | a mode VRAM holds, its pitch held to the mapping; the old mode put back otherwise |
| `CURSOR` | ENOSYS |

The first sender to take a primary owns it (the server rule). Errors:
`-22` a mode or rectangle that does not fit, `-38` no cursor, `-110` a FIFO
that stayed full or whose indices left the ring.

## Authority

`IPC`, `Memory`, `GraphicsSurfaceCreate`, `Driver`, `DeviceEnum`, `Mmio`,
`Pio` (`CAPSULE_REQUIRED_CAPS = 0x139018`); `Debug` optional
(`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Dma`, `Irq` or `Network`.

```text
allowed:   SVGA II claim, its ports, FIFO and visible framebuffer, one shared surface
forbidden: device memory in another process, DMA, input, network
```

## Privacy and persistence

Pixels live in the surface and VRAM only. Nothing is captured or kept.

## Runtime lifecycle

Claim, port grant; SVGA_REG_ID 2 agreed; the mode registers of the firmware saved;
the FIFO mapped and laid out as the vmw_fifo_create of Linux does (CONFIG_DONE
dropped, MIN at least a page in, MAX, NEXT_CMD and STOP at MIN, BUSY cleared
on an extended FIFO, CONFIG_DONE raised); the mode the firmware left kept
when it is 32-bit and fits, else 1024x768, else a smaller one VRAM holds;
WIDTH, HEIGHT, BITS_PER_PIXEL 32, ENABLE; BYTES_PER_LINE and FB_OFFSET read;
the framebuffer mapped; `driver.vmware_svga0` announced; serve.

## Failure model

Every step names its failure. One after the FIFO is touched writes the
firmware mode registers back (the compositor may still be drawing into the
firmware framebuffer), then gives back every map, the port grant and the
claim. A full FIFO is waited on for 100 ms, pinging the host with SYNC, and
the update dropped past that; the next frame redraws the area. Bring-up is
tried a bounded number of times (`nonos_libc::start_driver`).
