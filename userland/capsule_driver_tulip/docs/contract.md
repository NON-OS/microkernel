# capsule_driver_tulip: contracts, lifecycle and failures

What the capsule asks of the microkernel, the interface it serves, its
authority, what it keeps, how it runs and how it fails.

## Microkernel contract

The capsule uses only Mk/broker interfaces:

- `MkDeviceList` finds the part: DEC, 1011:0009 or 1011:0019, an Ethernet
  controller with a memory BAR1 of at least 128 bytes.
- `MkDeviceClaim` owns the device claim; `MkPciConfigWrite` sets memory
  decode, Bus Master and Interrupt Disable.
- `MkMmioMap` maps BAR1, the memory twin of the CSR file, so the capsule
  needs no port I/O.
- `MkDmaMap` takes three grants below 4 GiB (`MK_DMA_MAP_DMA32`): one
  coherent page for both rings, a receive pool and a transmit pool, the
  pools asking for the direction bits and asked again without them from a
  broker that does not know those bits yet.
- No `MkIrqBind`: the driver polls with every interrupt masked in CSR7.
- `MkIpcRecv` serves `driver.tulip0` on `service:4286:driver.tulip0`.

Only `net.core` and `net.l2` may send to `driver.tulip0`: the kernel holds the
endpoint to them (`src/services/registry/held_table.rs`).

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_HEALTHCHECK` | alive, both processes running, no fatal bus error | status word |
| `OP_LINK_STATUS` | up while both processes run (no PHY to ask) | 1 byte |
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
allowed:   tulip claim, BAR1 CSRs, DMA below 4 GiB, kernel randomness, raw-frame IPC
forbidden: IP stack, sockets, packet store, routing policy, the serial ROM address
```

## Privacy and persistence

Frames live only in the DMA pools and IPC payloads. The serial ROM, which
holds the factory address, is never read: the setup frame loads an address
drawn per bring-up into the perfect filter with broadcast, and the stack
sends from it. No multicast and no promiscuous mode.

## Runtime lifecycle

Claim, command bits, map BAR1, take the three grants; stop both processes,
software reset (CSR0.SWR), require SWR to clear and both processes to read
stopped; bus mode with back-to-back descriptors; mask every interrupt in
CSR7 and clear CSR5; draw the station address; hand every receive
descriptor to the part (end-of-ring on the last); point CSR3 and CSR4 at the
rings; post the setup frame and start the transmit process alone; once the
part has taken the frame, start the receive process too; serve. Each
recycled receive slot is followed by a receive poll demand, which wakes a
receive process that suspended for want of a buffer. Teardown stops and
resets the part before the first grant goes back.

## Failure model

Every wait has a deadline. A part that never leaves reset, a setup frame never
taken, or a part that never starts is refused with a named reason; the part
is stopped and reset and every grant and the claim go back, last taken first.
No entropy for the station address means the part is never started. Bring-up
is tried a bounded number of times (`nonos_libc::start_driver`). A fatal bus
error shows as `OP_HEALTHCHECK` failing with `-5`.
