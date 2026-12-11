# Driver Broker ABI: MMIO and IRQ grants

Part of the [Driver Broker ABI](driver_broker_abi.md).

## MMIO grants

```text
MkMmioMap(device_id: u64, claim_epoch: u64, bar_and_flags: u64,
          offset: u64, length: u64, out: *mut MmioMapOut) -> 0          MMMP 0x504D4D4D
MkMmioUnmap(grant_id: u64) -> 0                                         MMUM 0x4D554D4D

MmioMapOut { u64 user_va; u64 length; u64 grant_id; }   // 24 bytes
```

`mk_mmio_map(device_id, claim_epoch, bar_index, flags, offset, length, out)`,
`mk_mmio_unmap`. The call has seven inputs and six registers, so `a2` packs
`(bar_index << 32) | flags` (`src/syscall/microkernel/dispatch/unpack.rs`).
`flags` must be 0. The BAR must be an MMIO BAR of the claimed device and the
request must lie inside it (`src/hardware/broker/mmio/map.rs`).

Offset and length need not be page aligned, and the BAR need not start on a
page: a 2 KiB AHCI ABAR at a base ending in 0x800 is mapped by its whole page.
`MmioMapOut.user_va` is the VA of the requested first byte (it carries the same
offset inside its page as the physical address), and `length` is the bytes
usable from there. No mapped page may hold the MSI-X table or PBA of any device: the
mapping is cut short at the page below the first one it would reach, and
refused with `EPERM` when its first page holds one
(`src/hardware/broker/mmio/window.rs`). Pages are mapped user, read-write,
uncached and no-execute. If `out` cannot be written the grant is rolled back
and the call returns `EFAULT`.

## IRQ grants

```text
MkIrqBind(device_id: u64, claim_epoch: u64, irq_source: u32, flags: u32,
          vector_count: u32, out: *mut IrqBindOut) -> 0                 MIRB 0x4252494D
MkIrqPoll(grant_id: u64, out: *mut IrqPollOut) -> 0                     MIRP 0x5052494D
MkIrqAck(grant_id: u64) -> 0                                            MIRA 0x4152494D
MkIrqWait(grant_id: u64, last_seq: u64, timeout_ms: u64,
          out_seq: *mut u64) -> 0 | 1                                   MIRW 0x5752494D
MkIrqUnbind(grant_id: u64) -> 0                                         MIRU 0x5552494D

IrqBindOut { u64 grant_id; u64 vector; }     // 16 bytes
IrqPollOut { u64 seq;      u64 overflow; }   // 16 bytes
```

`mk_irq_bind`, `mk_irq_poll`, `mk_irq_ack`, `mk_irq_wait`, `mk_irq_unbind`
(`src/syscall/microkernel/irq/`). `flags` picks the delivery path, one at a
time (`src/hardware/broker/irq/types.rs`):

| Mode | `flags` | `irq_source` | `vector_count` |
|---|---|---|---|
| INTx | 0 | `irq_line` of the record | 0 |
| MSI | `BIND_MSI` (2) | 0 | 1 |
| MSI-X | `BIND_MSIX` (1) | 0 | 1 up to the vector count of the broker, and no more than the MSI-X table of the device holds |

An INTx bind resolves the line through the MADT interrupt overrides to a GSI
and routes it to a broker vector with the line masked. Only `MkIrqAck` unmasks
it (`src/hardware/broker/irq/release/ack.rs`), so a driver acknowledges once
after binding to open the line, and the line is masked again at each delivery
until the next acknowledgement. An MSI-X bind of N vectors allocates a
contiguous run: the grant ids are `grant_id + i` and the vectors `vector + i`
for `i` in `0..N`. MSI and MSI-X have no line mask, so `MkIrqAck` on them
changes nothing on the hardware.

`MkIrqPoll` copies the delivery counter of the grant (`seq`) and overflow counter.
`MkIrqWait` blocks until the counter moves past `last_seq`, the timeout lapses
(0 means 100 ms), or another wake reaches the process, and writes the current
sequence to `out_seq` for the next call. `grant_id == 0` waits on every grant
the caller holds. It returns 0, or `IRQ_WAIT_TIMED_OUT` (1) when it slept the
whole timeout and the sequence did not move
(`src/syscall/microkernel/irq/wait.rs`, `irq/timeout.rs`). A return of 0 can be
a spurious wake; the caller compares the sequence and waits again.
