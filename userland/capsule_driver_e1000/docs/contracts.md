# capsule_driver_e1000: contracts, authority and privacy

What `capsule_driver_e1000` asks of the kernel, the interface it serves, the authority it holds and what it keeps; part of [capsule_driver_e1000](../README.md).

## Microkernel contract

Hardware access is mediated by Mk and broker syscalls:

- `MkDeviceList` locates the Intel NIC record.
- `MkDeviceClaim` owns the NIC claim and claim epoch.
- `MkPciConfigWrite` writes the PCI Command word: Memory Space on, Bus Master
  off at the claim and on only after the reset, once both rings name the
  the memory of the driver.
- `MkMmioMap` maps BAR0, which must reach `BAR0_MIN_BYTES` (0x6000, past
  every register the bring-up writes), in the device record and as mapped.
- `MkDmaMap` allocates RX/TX descriptors and packet buffers.
- `MkDeviceRelease` gives the device back. It clears Bus Master and reads it
  back before it frees every grant, so the driver unmaps nothing by hand.
- `MkIpcRecv` and `MkIpcSend` serve `driver.e1000_0` on
  `service:4210:driver.e1000_0`.
- `CryptoRandom` draws the station address each boot.

No interrupt is bound. The driver polls its rings and never sets IMS
([`src/setup/sequence.rs`](../src/setup/sequence.rs)): an INTx line it held and never serviced would stay
masked and starve any device sharing it.

Only `net.core` and `net.l2` may send to `driver.e1000_0`. The kernel holds the
endpoint to them (`src/services/registry/held.rs`), by name and by pid.

The kernel never parses Ethernet, ARP, IP, TCP, UDP, DNS, DHCP, or socket
state. It only enforces capabilities and revokes grants.

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_HEALTHCHECK` | server liveness | status word |
| `OP_LINK_STATUS` | link-up state | 1 byte |
| `OP_MAC_ADDRESS` | the station address drawn this boot | 6 bytes |
| `OP_TX_PACKET` | transmit one Ethernet frame | status word |
| `OP_RX_PACKET` | poll one received frame | length plus frame bytes |
| `OP_RX_BATCH` | every frame waiting, numbered and kept until the next number; an empty request asks whether batches are served | count, then length plus frame bytes per frame |
| `OP_STATS` | live register and ring cursor snapshot | 48-byte state record |

## Authority

The manifest grants `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio` and
`Dma` (`CAPSULE_REQUIRED_CAPS = 0xB8018`). The station address is drawn with
`CryptoRandom`, which every capsule may call; no `Crypto`. It has no `Irq`, socket,
routing, firewall, filesystem, admin, or debug authority.

```text
allowed:   NIC claim, BAR0 MMIO, RX/TX DMA, kernel randomness, raw-frame IPC
forbidden: IP policy, socket policy, packet capture store, kernel drivers
```

## Privacy and persistence

Frames are transient. Packet data lives in DMA buffers and IPC payloads only
for the duration of RX/TX handling. The capsule does not persist captures,
record peers, keep application identity, or log payloads by default.
