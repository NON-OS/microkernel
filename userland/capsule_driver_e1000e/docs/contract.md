# capsule_driver_e1000e: contracts and authority

This page covers what the kernel grants the capsule, the interface it serves,
its authority and what it keeps.

## Microkernel contract

- `MkDeviceList` finds the first Intel Ethernet function whose ID is in
  `userland/capsule_driver_e1000e/src/constants/ids.rs`.
- `MkDeviceClaim` claims it; `MkPciConfigWrite` turns on Memory Space with
  Bus Master off. Bus Master goes on only with both units stopped and both
  rings naming the memory of the driver: after the reset, and on an I219 that
  has run on those rings and asks for a descriptor flush, for that flush,
  off again before the reset lands. `MkPciConfigRead` reads the I219
  descriptor ring status word (0xE4) before a reset.
- `MkMmioMap` maps BAR0, which must reach `BAR0_MIN_BYTES` (0x6000) in the
  device record and as mapped; `MkDmaMap` takes the RX ring, RX buffers, TX
  ring and TX buffers.
- `MkDeviceRelease` gives the device back. It clears Bus Master and reads it
  back before it frees every grant, so the driver unmaps nothing by hand.
- `MkIpcRecv` and `MkIpcSend` serve `service:4270:driver.e1000e_0`.
- `CryptoRandom` draws the station address each boot.

No interrupt is bound and IMS is never written.

## Interface contract

Same operations as `driver.e1000_0`: `OP_HEALTHCHECK`, `OP_LINK_STATUS`
(1 byte), `OP_MAC_ADDRESS` (6 bytes), `OP_TX_PACKET`, `OP_RX_PACKET`
(length and frame), `OP_RX_BATCH` (every waiting frame, numbered, kept
until the next number), `OP_STATS` on 7 (48-byte snapshot).

## Authority

`CAPSULE_REQUIRED_CAPS = 0xB8018`: IPC, Memory, Driver, DeviceEnum,
Mmio, Dma. No Crypto: `CryptoRandom`, which draws the station address, is
open to every capsule. `CAPSULE_OPTIONAL_CAPS = 0x100` (Debug) is granted
only by a `capsule-serial-debug` build; without it the `e1000e:` lines are
dropped. No Irq, Network, filesystem or admin authority.

## Privacy and persistence

Frames live in DMA buffers and IPC payloads only while they are handled.
The factory address is never used: a locally administered address is drawn
each boot, and bring-up fails closed without entropy. Nothing is stored.
