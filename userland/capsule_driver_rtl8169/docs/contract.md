# capsule_driver_rtl8169: contracts and authority

This page covers what the kernel grants the capsule, the interface it serves,
its authority and what it keeps.

## Microkernel contract

The capsule uses the broker for all hardware access:

- `MkDeviceList` locates the Realtek gigabit NIC.
- `MkDeviceClaim` owns the NIC claim.
- `MkPciConfigWrite` writes the PCI Command word: Memory Space on, Bus Master
  off at the claim and on only after the reset, once both rings name the
  the memory of the driver.
- `MkMmioMap` maps the register BAR.
- `MkDmaMap` allocates RX/TX descriptors and packet buffers.
- `MkDeviceRelease` gives the device back. It clears Bus Master and reads it
  back before it frees every grant, so the driver unmaps nothing by hand.
- `MkIpcRecv` and `MkIpcSend` serve `driver.rtl8169_0` on
  `service:4214:driver.rtl8169_0`.
- `CryptoRandom` draws the station address each boot (`userland/capsule_driver_rtl8169/src/init/mac.rs`).

The kernel mediates grants and teardown only. Network policy is userland. Only
`net.core` and `net.l2` may send to `driver.rtl8169_0`: the kernel holds the
endpoint to them (`src/services/registry/held.rs`), by name and by pid.

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_HEALTHCHECK` | server liveness | status word |
| `OP_LINK_STATUS` | link-up state | 1 byte |
| `OP_MAC_ADDRESS` | the station address drawn this boot | 6 bytes |
| `OP_TX_PACKET` | transmit one Ethernet frame | status word |
| `OP_RX_PACKET` | poll one received frame | length plus frame bytes |
| `OP_RX_BATCH` | every frame waiting, numbered and kept until the next number; an empty request asks whether batches are served | count, then length plus frame bytes per frame |
| `OP_STATS` | non-mutating register and ring snapshot | 48 bytes |

## Authority

The manifest grants `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio` and
`Dma` (`CAPSULE_REQUIRED_CAPS = 0xB8018`). The per-boot station address is
drawn with `CryptoRandom`, which every capsule may call, so no `Crypto`; the
driver polls, so no `Irq`. `CAPSULE_OPTIONAL_CAPS = 0x100`
(Debug) is granted only by a `capsule-serial-debug` build; without it the
`rtl8169:` lines are dropped. It has no PIO, socket, filesystem, admin, or
routing authority.

```text
allowed:   NIC claim, MMIO, DMA rings, kernel randomness, raw-frame IPC
forbidden: PIO, IP stack, sockets, persistent packet store, firewall
```

## Privacy and persistence

Network frames are transient. The capsule holds payloads in DMA buffers and
IPC buffers only while servicing RX/TX. It does not persist traffic, keep peer
identity, or implement analytics.
