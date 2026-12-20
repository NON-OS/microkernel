# capsule_driver_virtio_net: contracts and authority

What the capsule asks of the microkernel, the interface it serves, its
authority, and what it keeps.

## Microkernel contract

The capsule uses only Mk/broker interfaces:

- `MkDeviceList` locates the virtio network device.
- `MkDeviceClaim` owns the device claim.
- `MkPioGrant` takes the legacy of a transitional device I/O BAR, or `MkMmioMap`
  maps the register window (legacy MMIO, or the modern structures).
- Completions are polled: `setup::irq` turns the legacy INTx line off and no
  interrupt is bound, so the manifest holds no `Irq`.
- `MkDmaMap` and `MkDmaUnmap` allocate RX/TX rings and packet buffers.
- `MkIpcRecv` and `MkIpcSend` serve `driver.virtio_net0` on
  `service:4204:driver.virtio_net0`.

The kernel remains mechanism only: capability checks, address spaces, IPC, and
grant revocation. Network protocol logic belongs to userland network capsules.
Only `net.core` and `net.l2` may send to `driver.virtio_net0`: the kernel holds
the endpoint to them (`src/services/registry/held.rs`), by name and by pid.

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_HEALTHCHECK` | server liveness | status word |
| `OP_LINK_STATUS` | link-up state | 1 byte |
| `OP_MAC_ADDRESS` | the station address drawn this boot | 6 bytes |
| `OP_TX_PACKET` | queue one Ethernet frame, 14 to 1514 bytes; `E_AGAIN` while every transmit buffer is still the device | status word |
| `OP_RX_PACKET` | poll one received frame, at most 1514 bytes | length plus frame bytes |
| `OP_RX_BATCH` | every received frame waiting, in one reply; a request carrying a u32 batch number takes frames, and the same number asks again for a lost reply | frames |

## Authority

The manifest grants `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio`, `Dma`
and `Pio` (`CAPSULE_REQUIRED_CAPS = 0x1B8018`); the driver polls, so no `Irq`.
`Debug` is optional (`CAPSULE_OPTIONAL_CAPS = 0x100`): only a `capsule-serial-debug` build grants it.
The per-boot station address is drawn with `crypto_random`, which every capsule may call, so no
`Crypto`. It has no socket, route table,
firewall, DNS, DHCP, filesystem, or admin authority.

```text
allowed:   virtio NIC claim, MMIO or PIO registers, DMA rings, kernel randomness, raw-frame IPC
forbidden: IP stack, sockets, packet store, routing policy, kernel drivers
```

## Privacy and persistence

Frames live only in RX/TX DMA buffers and IPC payloads, and only until they
are delivered: a receive buffer is wiped before it goes back to the device, a
transmit buffer at the first send or receive poll (net.core polls every
cycle) after the device returns it, and the request, reply and batch buffers
once the frame has gone on. The capsule does not persist
traffic, track application identity, keep captures, or log packet payloads or
its station address.
