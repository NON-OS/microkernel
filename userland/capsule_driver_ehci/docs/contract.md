# capsule_driver_ehci: contracts and authority

This page covers what the kernel grants the capsule, the interface it serves,
its authority and what it keeps.

## Microkernel contract

- `MkDeviceList` finds the first function of class 0Ch, subclass 03h,
  interface 20h whose BAR0 is a memory range of at least 256 bytes.
- `MkDeviceClaim`; `MkPciConfigWrite` sets Memory Space, Bus Master and
  Interrupt Disable.
- `MkMmioMap` maps BAR0. Firmware is let go through the USB legacy support
  capability at HCCPARAMS.EECP: `MkPciConfigWrite` sets USBLEGSUP
  OS-owned semaphore and clears USBLEGCTLSTS SMI enables and status, the
  bits `src/hardware/broker/pci/quirk_bits` allows an EHCI function there.
- `MkDmaMap` maps one 76 KiB coherent region below 4 GiB: the frame list,
  the QHs, the qTDs and every buffer.

## Interface contract

The host wire of `driver.xhci0`, the ops a high-speed root port needs:
health (1), port status (3), enable (4) and disable (5) slot, address
device (6), device (7) and configuration (8) descriptors, interrupt IN
endpoint (9) and its reads (0xE), control transfer (0xB), bulk configure
(0x10), OUT (0x11), IN (0x12), reset (0x13) and the polled bulk IN (0x14).
Port status shows only high-speed devices, at speed 3; a port handed to
the companion reads as empty here. Isochronous ops answer -22. A bulk IN
while the polled IN is armed answers -16; each armed polled IN holds a
place of its own, so devices poll side by side, below one hub too, and
with every place held the first poll of a further device answers -16. Errors:
-5 bus, timeout or not the device of this host, -11 nothing yet, -16 busy, -22
malformed, -32 STALL.

## Authority

`CAPSULE_REQUIRED_CAPS = 0xB8018`: IPC, Memory, DeviceEnum, Driver, Mmio
and Dma. `CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, in a serial-debug build.
No Pio and no Irq: the controller is polled.

## Privacy and persistence

Transfers pass through without being kept or logged. One console line at
start names the controller vendor and device.
