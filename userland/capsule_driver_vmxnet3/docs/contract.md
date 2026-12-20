# capsule_driver_vmxnet3: the contracts, authority and privacy

This page covers the system calls the capsule makes, the interface it serves, the authority it holds, and its privacy and persistence posture.

## Microkernel contract

- `MkDeviceList` finds the device: VMware, 15ad:07b0, with memory BAR0 and
  BAR1 of at least 4 KiB each.
- `MkDeviceClaim` owns the claim; `MkPciConfigWrite` sets memory decode,
  Bus Master and Interrupt Disable.
- `MkMmioMap` maps BAR0 (interrupt masks, producer doorbells) and BAR1
  (revision, shared-area address, commands, MAC).
- `MkDmaMap` takes three grants: a coherent control grant (DriverShared, the
  queue table and every ring), a receive pool asked `FROM_DEVICE` and a
  transmit pool asked `TO_DEVICE`, asked again without the direction bits
  from a broker that does not know them yet. The device takes 64-bit
  addresses, so no grant is held below 4 GiB.
- No `MkIrqBind`: the driver polls; intrCtrl disables every interrupt and
  interrupt 0 is masked.
- `MkIpcRecv` serves `driver.vmxnet3_0` on `service:4276:driver.vmxnet3_0`.

Only `net.core` and `net.l2` may send to `driver.vmxnet3_0`: the kernel
holds the endpoint to them (`src/services/registry/held_table.rs`).

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_HEALTHCHECK` | alive, and GET_QUEUE_STATUS shows neither queue stopped and no queue error in ECR | status word |
| `OP_LINK_STATUS` | GET_LINK bit 0 | 1 byte |
| `OP_MAC_ADDRESS` | the station address drawn this boot | 6 bytes |
| `OP_TX_PACKET` | queue one Ethernet frame | status word |
| `OP_RX_PACKET` | one received frame | length plus frame bytes |
| `OP_RX_BATCH` | every received frame waiting, kept per batch number until the next one | frames |

## Authority

`IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio` and `Dma`
(`CAPSULE_REQUIRED_CAPS = 0xB8018`); `Debug` optional
(`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Irq`, `Pio`, `Network` or `Crypto`:
the station address is drawn with `CryptoRandom`, which every capsule may
call.

```text
allowed:   vmxnet3 claim, BAR0/BAR1 registers, DMA grants, kernel randomness, raw-frame IPC
forbidden: IP stack, sockets, packet store, routing policy, kernel drivers, the host MAC
```

## Privacy and persistence

Frames live only in the pools and IPC payloads. The address of the hypervisor is
never asked for (no GET_PERM_MAC): MACL/MACH carry an address drawn per
bring-up, which is the one the device filters on.
