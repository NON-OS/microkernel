# capsule_driver_rtl8139: contracts and authority

What the capsule asks of the microkernel, the interface it serves, its
authority, and what it keeps.

## Microkernel contract

The capsule reaches the NIC through broker authority only:

- `MkDeviceList` locates the RTL8139 PCI function.
- `MkDeviceClaim` owns the NIC claim.
- `MkPciConfigWrite` writes Bus Master off at the claim and on only after the
  reset, once the receive buffer and transmit slots name the memory of the driver. I/O decode is the kernel boot pass to turn on; the broker does
  not let a driver write it.
- `MkPioGrant`, `MkPioRead`, and `MkPioWrite` access the port BAR.
- `MkDmaMap` allocates the receive buffer and transmit slots with
  `MK_DMA_MAP_DMA32`, and each grant is held to end below 4 GiB: RBSTART and
  TSAD are 32 bits wide.
- `MkDeviceRelease` gives the device back. It clears Bus Master and reads it
  back before it frees every grant, so the driver unmaps nothing by hand.
- `MkIpcRecv` and `MkIpcSend` serve `driver.rtl8139_0` on
  `service:4212:driver.rtl8139_0`.
- `CryptoRandom` draws the station address each boot ([`src/init/mac.rs`](../src/init/mac.rs)).

The kernel does not route packets or retain network policy. Only `net.core` and
`net.l2` may send to `driver.rtl8139_0`: the kernel holds the endpoint to them
(`src/services/registry/held.rs`), by name and by pid.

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

The manifest grants `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Dma` and
`Pio` (`CAPSULE_REQUIRED_CAPS = 0x198018`). The per-boot station address is
drawn with `CryptoRandom`, which every capsule may call, so no `Crypto`; the
driver polls, so no `Irq`. It has no MMIO, socket,
filesystem, admin, debug, or routing authority.

```text
allowed:   port BAR PIO, DMA packet buffers, kernel randomness, raw-frame IPC
forbidden: MMIO, IP stack, socket table, packet capture storage, firewall
```

## Privacy and persistence

RX/TX payloads are ephemeral. The capsule does not persist frames, keep peer
history, store packet captures, or log payloads. Buffers are broker resources
and are revoked on exit.
