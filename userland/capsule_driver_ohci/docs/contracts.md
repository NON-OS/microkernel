# capsule_driver_ohci: the contracts

This page gives the microkernel contract of the driver, the interface it offers, and the authority it holds.

## Microkernel contract

- `MkDeviceList` finds the first function of class 0Ch, subclass 03h,
  interface 10h whose BAR0 is a memory range covering the root ports.
- `MkDeviceClaim` claims it; `MkPciConfigWrite` sets Memory Space, Bus
  Master and Interrupt Disable. No vendor register is written.
- `MkMmioMap` maps BAR0. The SMM driver of Firmware, when it owns the
  controller, is asked to give it up (OwnershipChangeRequest), and legacy
  keyboard emulation is turned off through HceControl.
- `MkDmaMap` maps one 68 KiB coherent region below 4 GiB: the HCCA, the
  EDs, the TDs and every buffer.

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

`CAPSULE_REQUIRED_CAPS = 0xB8018`: IPC, Memory, DeviceEnum, Driver, Mmio
and Dma. `CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, in a serial-debug build.
No Pio and no Irq: the controller is polled.
