# capsule_driver_pcnet: contracts and authority

This page covers what the kernel grants the capsule, the interface it serves,
its authority and what it keeps.

## Microkernel contract

The capsule uses only Mk/broker interfaces:

- `MkDeviceList` finds the part: AMD, 1022:2000, an Ethernet controller with
  a memory BAR1 of at least 32 bytes.
- `MkDeviceClaim` owns the device claim; `MkPciConfigWrite` sets memory
  decode, Bus Master and Interrupt Disable.
- `MkMmioMap` maps BAR1, the 32-byte memory twin of the I/O register file,
  so the capsule needs no port I/O.
- `MkDmaMap` takes three grants below 4 GiB (`MK_DMA_MAP_DMA32`): one
  coherent page for the init block and both rings, a receive pool and a
  transmit pool. The pools ask for the direction bits (`FROM_DEVICE`,
  `TO_DEVICE`) and are asked again without them from a broker that does not
  know those bits yet.
- No `MkIrqBind`: the driver polls, never sets INEA, and masks every cause.
- `MkIpcRecv` serves `driver.pcnet0` on `service:4274:driver.pcnet0`.

Only `net.core` and `net.l2` may send to `driver.pcnet0`: the kernel holds the
endpoint to them (`src/services/registry/held_table.rs`).

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_HEALTHCHECK` | alive, with both engines on (CSR0 RXON and TXON) | status word |
| `OP_LINK_STATUS` | BCR4 LEDOUT, the link | 1 byte |
| `OP_MAC_ADDRESS` | the station address drawn this boot | 6 bytes |
| `OP_TX_PACKET` | queue one Ethernet frame | status word |
| `OP_RX_PACKET` | one received frame | length plus frame bytes |
| `OP_RX_BATCH` | every received frame waiting, kept per batch number until the next one | frames |

## Authority

The manifest grants `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio` and
`Dma` (`CAPSULE_REQUIRED_CAPS = 0xB8018`). `Debug` is optional
(`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Irq`, no `Pio`, no `Network`: that
belongs to the stack. No `Crypto`: the per-boot station address is drawn
with `CryptoRandom`, which every capsule may call.

```text
allowed:   PCnet claim, BAR1 registers, DMA below 4 GiB, kernel randomness, raw-frame IPC
forbidden: IP stack, sockets, packet store, routing policy, kernel drivers, the APROM address
```

## Privacy and persistence

Frames live only in the DMA pools and IPC payloads. The APROM, which holds the
factory address, is never read: the init block carries an address drawn per
bring-up, and that address is the one the part filters on and sends from.
