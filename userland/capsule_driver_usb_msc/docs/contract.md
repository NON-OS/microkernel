# capsule_driver_usb_msc: contracts and authority

What the capsule asks of the microkernel, the interface it serves, its
authority, and what it keeps.

## Microkernel contract

The manifest grants only `CoreExec`, `IPC` and `Memory`:

```text
CAPSULE_REQUIRED_CAPS = 0x19
```

The service receives requests with `MkIpcRecvFrom`, replies with `MkIpcReply`
(or `MkIpcSend` to the kernel reply inbox), and calls driver.xhci0 with
`MkIpcCall`. It makes no enumeration, MMIO, IRQ, DMA, or PIO broker syscalls.
Its only state is in process memory: the bound device, BOT tags, counters.

No capsule may send to `driver.usb_msc0`: the kernel holds the endpoint to an
empty list (`src/services/registry/held.rs`), so only the block of the kernel
client reaches it, by name or by pid. Every op but the health check also
checks for sender pid 0 itself ([`src/server/admits.rs`](../src/server/admits.rs)).

## Authority

This capsule has no hardware authority. It cannot enumerate USB controllers,
claim PCI devices, map controller registers, bind interrupts, allocate DMA, or
touch I/O ports. It receives descriptor bytes and command status wrappers over
IPC, then returns class-driver decisions and BOT command wrappers to its caller.

```text
allowed:   descriptor classification, BOT/SCSI framing, status accounting
forbidden: xHCI ownership, USB scheduling, DMA buffers, block cache, filesystem policy
```

## Interface contract

| Operation | Input | Output |
|---|---|---|
| `OP_HEALTHCHECK` | none | status |
| `OP_PROBE_CONFIG` | raw USB configuration descriptor | MSC bindings |
| `OP_BUILD_INQUIRY` | none | BOT CBW for SCSI INQUIRY |
| `OP_BUILD_READ_CAPACITY10` | none | BOT CBW for READ CAPACITY(10) |
| `OP_BUILD_READ10` | `lba_le32, blocks_le16` | BOT CBW for READ(10) |
| `OP_BUILD_WRITE10` | `lba_le32, blocks_le16` | BOT CBW for WRITE(10) |
| `OP_BUILD_TEST_UNIT_READY` / `OP_BUILD_REQUEST_SENSE` | none | BOT CBW for that command |
| `OP_ACCEPT_CSW` | 13-byte BOT CSW | status |
| `OP_DECODE_INQUIRY` / `OP_DECODE_CAPACITY` / `OP_DECODE_SENSE` | the SCSI data-in bytes | decoded fields |
| `OP_GET_STATE` | none | counters, the search report, then the re-bind generation (`u32`) |
| `OP_BLK_CAPACITY` / `OP_BLK_FLUSH` | none; kernel (pid 0) only | blocks, block length / status |
| `OP_BLK_READ` / `OP_BLK_WRITE` | `lba_le64, sectors_le32` (+ data), at most 64 sectors | data / status |

Unknown operations reply `E_BAD_OP`. Malformed descriptors or command bodies
reply `E_INVAL`. Valid descriptors without a SCSI-transparent BOT interface
reply `E_NO_MSC`.

## Privacy and persistence

The capsule does not store product strings, serial numbers, raw descriptors,
SCSI payloads, or block data. It keeps only the current endpoint binding table,
the last issued BOT tag, diagnostic counters, and a digest of the served
device INQUIRY and serial number, in process memory. Capsule teardown
drops that memory through normal userland process cleanup.
