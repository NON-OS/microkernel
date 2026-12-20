# capsule_driver_vmmdev: contracts and authority

This page covers what the kernel grants the capsule, the interface it serves,
its authority and what it keeps.

## Microkernel contract

- `MkDeviceList` finds the device: 80ee:cafe with an I/O BAR0 (the request
  port) and a memory BAR1 (VMMDevMemory, the event page).
- `MkDeviceClaim`; `MkPciConfigWrite` sets memory decode, Bus Master and
  Interrupt Disable.
- `MkPioGrant` on BAR0; `MkMmioMap` of the first page of BAR1; `MkDmaMap` of one
  coherent page below 4 GiB for the requests.
- `MkInputEventPost` for each position. No `MkIrqBind`: the driver polls
  the event page every 4 ms.
- `service:4284:driver.vmmdev0` is held to the kernel alone; nothing calls
  the driver.

## Interface contract

No IPC is served. The driver posts `INPUT_KIND_POINTER_ABS` with `x`, `y`
from 0 to `INPUT_ABS_MAX` (libc `input_abs_scale` from VMMDev 0..0xFFFF),
once per new position, and only while the integration of the host is on.

## Authority

`IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio`, `Dma`, `Pio`, `InputSource`
(`CAPSULE_REQUIRED_CAPS = 0x3B8018`); `Debug` optional
(`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Irq`, `Network` or `FileSystem`.

```text
allowed:   VMMDev request port, event page, one request page; posting pointer positions
forbidden: HGCM (shared clipboard, folders, guest properties), display hints,
           guest windows on the host desktop, ballooning, credentials, host time
```

## Privacy and persistence

The host is told the interface version, an unknown 64-bit guest, no
capabilities and that the guest takes absolute positions. No Guest
Additions version or name is claimed, no facility status reported, and no
HGCM connection made, so the host can neither push nor pull clipboard,
files or properties. Nothing is stored.
