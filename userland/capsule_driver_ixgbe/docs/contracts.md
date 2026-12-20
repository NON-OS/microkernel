# capsule_driver_ixgbe: contracts, authority and privacy

What `capsule_driver_ixgbe` asks of the kernel, the interface it serves, the authority it holds and what it keeps; part of [capsule_driver_ixgbe](../README.md).

## Microkernel contract

- `MkDeviceList` finds the first Intel Ethernet function whose ID is in the
  table: `facts/ids.rs` (as observed, unverified).
- `MkDeviceClaim` claims it; `MkPciConfigWrite` turns on Memory Space and
  Bus Master Enable.
- `MkMmioMap` maps BAR0; `MkDmaMap` takes the RX ring, RX buffers, TX ring
  and TX buffers.
- `MkIpcRecv` and `MkIpcSend` serve `service:4248:driver.ixgbe_0`.
- `CryptoRandom` draws the station address each boot.

No interrupt is bound and every cause is masked (EIMC and EIMC_EX).

## Interface contract

Same operations as `driver.e1000_0`: `OP_HEALTHCHECK`, `OP_LINK_STATUS`
(1 byte), `OP_MAC_ADDRESS` (6 bytes), `OP_TX_PACKET`, `OP_RX_PACKET`
(length and frame), `OP_STATS` on 7 (48-byte snapshot, with RXCTRL and DMATXCTL
where e1000 has RCTL and TCTL).

## Authority

`CAPSULE_REQUIRED_CAPS = 0xB8018`: IPC, Memory, Driver, DeviceEnum,
Mmio, Dma. No Crypto: `CryptoRandom`, which draws the station address, is
open to every capsule. `CAPSULE_OPTIONAL_CAPS = 0x100` (Debug) is granted
only by a `capsule-serial-debug` build; without it the `ixgbe:` lines are
dropped. No Irq, Network, filesystem or admin authority.

## Privacy and persistence

Frames live in DMA buffers and IPC payloads only while they are handled.
The factory address is never used: a locally administered address is drawn
each boot, before either queue is enabled, and bring-up fails closed without
entropy. Nothing is stored.
