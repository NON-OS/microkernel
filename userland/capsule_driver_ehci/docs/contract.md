# capsule_driver_ehci: contracts and authority

This page covers what the kernel grants the capsule, the interface it serves,
its authority and what it keeps.

## Microkernel contract

- The device list gives every function of class 0Ch, subclass 03h,
  interface 20h whose BAR0 is a memory range of at least 256 bytes, up to
  eight ([`discover.rs:17-18`](../src/setup/discover.rs#L17-L18 "EHCI"), [`pci.rs:20-26`](../src/facts/pci.rs#L20-L26 "CLASS_SERIAL"),
  [`front.rs:23`](../../capsule_driver_uhci/src/server/many/front.rs#L23 "MAX_HC")).
- `mk_device_claim` (MkDeviceClaim); `mk_pci_config_write` sets Memory Space, Bus Master and
  Interrupt Disable ([`claim.rs:20`](../src/setup/claim.rs#L20 "mk_device_claim"), [`pci.rs:17-22`](../src/setup/pci.rs#L17-L22 "PCI")).
- An MMIO map of BAR0 ([`sequence.rs:20`](../src/setup/sequence.rs#L20 "mmio_map_into")). Firmware is let go through the USB
  legacy support capability at HCCPARAMS.EECP: a config write sets the
  USBLEGSUP OS-owned semaphore and clears the SMI enables and their status
  ([`handoff.rs:17-20`](../src/setup/handoff.rs#L17-L20 "legacy")), the bits
  `src/hardware/broker/pci/quirk_bits` allows an EHCI function there
  ([`mod.rs:40-46`](../../../src/hardware/broker/pci/quirk_bits/mod.rs#L40-L46 "EHCI")).
- One 76 KiB coherent DMA region below 4 GiB: the frame list,
  the QHs, the qTDs and every buffer ([`sequence.rs:21`](../src/setup/sequence.rs#L21 "MK_DMA_MAP_COHERENT"),
  [`region.rs:16`](../src/platform/region.rs#L16 "DMA"), [`layout.rs:17-20`](../src/sched/layout.rs#L17-L20 "KiB")).

## Interface contract

The host wire of `driver.xhci0`, the ops a high-speed root port needs:
health (1), port status (3), enable (4) and disable (5) slot, address
device (6), device (7) and configuration (8) descriptors, interrupt IN
endpoint (9) and its reads (0xE), control transfer (0xB), bulk configure
(0x10), OUT (0x11), IN (0x12), reset (0x13), the polled bulk IN (0x14),
routed address (0x20), hub configure (0x21) and the second bulk pair (0x23)
([`ops.rs:21-39`](../src/wire/ops.rs#L21-L39 "OP_HEALTHCHECK"), [`dispatch.rs:36-54`](../src/server/dispatch.rs#L36-L54 "OP_HEALTHCHECK")).
Port status shows only high-speed devices; a port handed to
the companion reads as empty here ([`ports.rs:17-19`](../src/server/handlers/ports.rs#L17-L19 "port")). A slot reports speed 3
([`wire_portsc.rs:25`](../src/hc/wire_portsc.rs#L25 "SPEED_HIGH")). Isochronous ops answer -22 ([`ops.rs:17-19`](../src/wire/ops.rs#L17-L19 "isochronous")). A bulk IN
while the polled IN is armed answers -16 ([`transfer.rs:17-20`](../src/server/handlers/transfer.rs#L17-L20 "bulk"),
[`transfer.rs:47`](../src/server/handlers/transfer.rs#L47 "E_BUSY")); each armed polled IN holds a
place of its own, so devices poll side by side, and
with every place held the first poll of a further device answers -16 ([`poll.rs:20-23`](../src/server/handlers/poll.rs#L20-L23 "E_AGAIN")). Errors:
-1 a slot another client holds, -5 bus or timeout, -11 nothing yet, -16 busy, -22
malformed, -32 STALL ([`limits.rs:20-26`](../src/wire/limits.rs#L20-L26 "multiplexer")).

## Authority

`CAPSULE_REQUIRED_CAPS = 0xB8018`: IPC, Memory, DeviceEnum, Driver, Mmio
and Dma ([Capsule.mk](../Capsule.mk#L14-L18 "IPC")). `CAPSULE_OPTIONAL_CAPS = 0x100`: Debug, in a serial-debug build
([Capsule.mk](../Capsule.mk#L19-L20 "Debug")). No Pio and no Irq: the controller is polled ([Capsule.mk](../Capsule.mk#L16-L17 "Pio")).

## Privacy and persistence

One console line at start names the controller vendor and device, the one line the driver gives once it serves
([`say.rs:17-30`](../src/say.rs#L17-L30 "console")).
