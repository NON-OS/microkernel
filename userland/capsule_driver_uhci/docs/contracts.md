# capsule_driver_uhci: contracts, authority and privacy

What `capsule_driver_uhci` asks of the kernel, the interface it serves, the authority it holds and what it keeps; part of [capsule_driver_uhci](../README.md).

## Microkernel contract

- `MkDeviceList` finds the first function of class 0Ch, subclass 03h,
  interface 00h whose BAR4 is an I/O range of at least 32 ports.
- `MkDeviceClaim` claims it. `MkPciConfigRead` checks that firmware left
  I/O decode on; `MkPciConfigWrite` sets Bus Master and Interrupt Disable
  and writes LEGSUP (0xC0), the bits `src/hardware/broker/pci/quirk_bits`
  allows a UHCI function, to turn firmware keyboard and SMI traps off.
- `MkPioGrant` grants BAR4; every register access is `MkPioRead` or
  `MkPioWrite`.
- `MkDmaMap` maps one 28 KiB coherent region below 4 GiB: the frame list,
  the queue heads, the TDs and every buffer.

## Interface contract

The host wire of `driver.xhci0`, the ops a full-speed root port needs:
health (1), port status (3), enable (4) and disable (5) slot, address
device (6), device (7) and configuration (8) descriptors, interrupt IN
endpoint (9) and its reads (0xE), control transfer (0xB), bulk configure
(0x10), OUT (0x11), IN (0x12), reset (0x13) and the polled bulk IN (0x14).
Port status is in xHCI PORTSC form: connected, enabled, speed 1 full or 2
low, connect change. Isochronous ops answer -22. A bulk IN while
the polled IN is armed answers -16; each armed polled IN holds a place of
its own, so devices poll side by side, below one hub too, and with every
place held the first poll of a further device answers -16. Errors:
-5 bus or timeout, -11 nothing yet, -16 busy, -22 malformed, -32 STALL.

## Authority

`CAPSULE_REQUIRED_CAPS = 0x198018`: IPC, Memory, DeviceEnum, Driver, Dma
and Pio. `CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, in a serial-debug build.
No Mmio and no Irq: the controller is polled.

## Privacy and persistence

Transfers pass through without being kept or logged. One console line at
start names the controller vendor and device.
