# Driver Broker ABI: MMIO and IRQ grants

Part of the [Driver Broker ABI](driver_broker_abi.md).

## MMIO grants

```text
MkMmioMap(device_id: u64, claim_epoch: u64, bar_and_flags: u64,
          offset: u64, length: u64, out: *mut MmioMapOut) -> 0          MMMP 0x504D4D4D
MkMmioUnmap(grant_id: u64) -> 0                                         MMUM 0x4D554D4D

MmioMapOut { u64 user_va; u64 length; u64 grant_id; }   // 24 bytes
```

Numbers [`src/syscall/microkernel/numbers/hardware.rs:46-47`](../../src/syscall/microkernel/numbers/hardware.rs#L46-L47 "SYS_MMIO_MAP"); `MmioMapOut` [`src/syscall/microkernel/mmio/map.rs:30-39`](../../src/syscall/microkernel/mmio/map.rs#L30-L39 "MmioMapOut").
`mk_mmio_map(device_id, claim_epoch, bar_index, flags, offset, length, out)`,
`mk_mmio_unmap` ([`userland/libc/src/broker/mmio.rs:31`](../../userland/libc/src/broker/mmio.rs#L31 "mk_mmio_map"), [`userland/libc/src/broker/mmio.rs:48`](../../userland/libc/src/broker/mmio.rs#L48 "mk_mmio_unmap")). The call has seven inputs and six registers, so `a2` packs
`(bar_index << 32) | flags` ([`src/syscall/microkernel/dispatch/unpack.rs:35-43`](../../src/syscall/microkernel/dispatch/unpack.rs#L35-L43 "mmio_map")).
`flags` is 0 for an uncached mapping or `MK_MMIO_MAP_WC` (1) for write-combining, which only a
prefetchable BAR takes (`EINVAL` otherwise); any other bit is `ENOTSUP`
([`src/hardware/broker/mmio/memory_type.rs:48-61`](../../src/hardware/broker/mmio/memory_type.rs#L48-L61 "choose"), [`src/syscall/microkernel/mmio/errno_map.rs:25-46`](../../src/syscall/microkernel/mmio/errno_map.rs#L25-L46 "errno_for")). Where the kernel maps the range itself,
the mapping takes the type of the kernel mapping whatever was asked. The BAR must be an MMIO BAR of the claimed device and the
request must lie inside it ([`src/hardware/broker/mmio/map.rs:44-68`](../../src/hardware/broker/mmio/map.rs#L44-L68 "map_for_caller")).

Offset and length need not be page aligned, and the BAR need not start on a
page: a 2 KiB AHCI ABAR at a base ending in 0x800 is mapped by its whole page.
`MmioMapOut.user_va` is the VA of the requested first byte (it carries the same
offset inside its page as the physical address), and `length` is the bytes
usable from there ([`src/hardware/broker/mmio/map.rs:66`](../../src/hardware/broker/mmio/map.rs#L66 "in_page")). No mapped page may hold the MSI-X table or PBA of any device: the
mapping is cut short at the page below the first one it would reach, and
refused with `EPERM` when its first page holds one
([`src/hardware/broker/mmio/window.rs:32-37`](../../src/hardware/broker/mmio/window.rs#L32-L37 "MSI-X")). Pages are mapped user, read-write,
not executable, and uncached unless write-combining was granted
([`src/memory/paging/manager/api/mapping/map_user_mmio.rs:44-52`](../../src/memory/paging/manager/api/mapping/map_user_mmio.rs#L44-L52 "PagePermissions"), [`src/memory/paging/types/permissions/convert.rs:43-45`](../../src/memory/paging/types/permissions/convert.rs#L43-L45 "EXECUTE")). If `out` cannot be written the grant is rolled back
and the call returns `EFAULT` ([`src/syscall/microkernel/mmio/map.rs:86-89`](../../src/syscall/microkernel/mmio/map.rs#L86-L89 "write_user_value")).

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

Numbers [`src/syscall/microkernel/numbers/hardware.rs:46-50`](../../src/syscall/microkernel/numbers/hardware.rs#L46-L50 "SYS_IRQ_BIND"); the two records and their sizes [`src/syscall/microkernel/irq/out.rs:27-43`](../../src/syscall/microkernel/irq/out.rs#L27-L43 "IrqBindOut").
`mk_irq_bind`, `mk_irq_poll`, `mk_irq_ack`, `mk_irq_wait`, `mk_irq_unbind`
([`userland/libc/src/broker/irq.rs:39`](../../userland/libc/src/broker/irq.rs#L39 "mk_irq_bind"), [`userland/libc/src/broker/irq.rs:71`](../../userland/libc/src/broker/irq.rs#L71 "mk_irq_poll"), [`userland/libc/src/broker/irq.rs:64`](../../userland/libc/src/broker/irq.rs#L64 "mk_irq_ack"), [`userland/libc/src/broker/irq_wait.rs:37`](../../userland/libc/src/broker/irq_wait.rs#L37 "mk_irq_wait"), [`userland/libc/src/broker/irq.rs:57`](../../userland/libc/src/broker/irq.rs#L57 "mk_irq_unbind")). `flags` picks the delivery path, one at a
time ([`src/hardware/broker/irq/types.rs:27-29`](../../src/hardware/broker/irq/types.rs#L27-L29 "BIND_MSIX")):

| Mode | `flags` | `irq_source` | `vector_count` |
|---|---|---|---|
| INTx | 0 | `irq_line` of the record ([`src/hardware/broker/irq/validate/intx.rs:29-40`](../../src/hardware/broker/irq/validate/intx.rs#L29-L40 "flags")) | 0 |
| MSI | `BIND_MSI` (2) | 0 | 1 ([`src/hardware/broker/irq/validate/msi.rs:34-40`](../../src/hardware/broker/irq/validate/msi.rs#L34-L40 "vector_count")) |
| MSI-X | `BIND_MSIX` (1) | 0 | 1 up to the vector count of the broker, and no more than the MSI-X table of the device holds ([`src/hardware/broker/irq/validate/msix.rs:60-65`](../../src/hardware/broker/irq/validate/msix.rs#L60-L65 "pool_capacity")) |

An INTx bind resolves the line through the MADT interrupt overrides to a GSI
and routes it to a broker vector with the line masked ([`src/hardware/broker/irq/bind/intx.rs:44-60`](../../src/hardware/broker/irq/bind/intx.rs#L44-L60 "MADT")). Only `MkIrqAck` unmasks
it ([`src/hardware/broker/irq/release/ack.rs:33-35`](../../src/hardware/broker/irq/release/ack.rs#L33-L35 "Intx")), so a driver acknowledges once
after binding to open the line, and the line is masked again at each delivery
until the next acknowledgement ([`src/hardware/broker/irq/dispatch.rs:55`](../../src/hardware/broker/irq/dispatch.rs#L55 "mask")). An MSI-X bind of N vectors allocates a
contiguous run: the grant ids are `grant_id + i` and the vectors `vector + i`
for `i` in `0..N` ([`src/hardware/broker/irq/bind/grant_run.rs:41-49`](../../src/hardware/broker/irq/bind/grant_run.rs#L41-L49 "base_grant")). MSI and MSI-X have no line mask, so `MkIrqAck` on them
changes nothing on the hardware ([`src/hardware/broker/irq/release/ack.rs:36-41`](../../src/hardware/broker/irq/release/ack.rs#L36-L41 "Msix")).

`MkIrqPoll` copies the delivery counter of the grant (`seq`) and overflow counter.
`MkIrqWait` blocks until the counter moves past `last_seq`, the timeout lapses
(0 means 100 ms, and a longer timeout is cut to 5000 ms; [`src/syscall/microkernel/irq/bound.rs:23-31`](../../src/syscall/microkernel/irq/bound.rs#L23-L31 "DEFAULT_WAIT_MS")), or another wake reaches the process, and writes the current
sequence to `out_seq` for the next call. `grant_id == 0` waits on every grant
the caller holds. It returns 0, or `IRQ_WAIT_TIMED_OUT` (1) when it slept the
whole timeout and the sequence did not move
([`src/syscall/microkernel/irq/wait.rs:17-22`](../../src/syscall/microkernel/irq/wait.rs#L17-L22 "grant_id"), [`src/syscall/microkernel/irq/timeout.rs:25-37`](../../src/syscall/microkernel/irq/timeout.rs#L25-L37 "IRQ_WAIT_TIMED_OUT")). A return of 0 can be
a spurious wake; the caller compares the sequence and waits again.
