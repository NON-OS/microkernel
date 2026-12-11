# Broker API: Interrupts

Part of [Broker API](broker-api.md).

## Interrupts

`mk_irq_bind(device_id, epoch, irq_source, flags, vector_count, out)` binds one
of three kinds, and `mk_irq_bind` documents them
([`userland/libc/src/broker/irq.rs:39-73`](../../userland/libc/src/broker/irq.rs#L39-L73 "mk_irq_bind")):

- `flags` 0 is legacy INTx: `irq_source` is the line of the record and `vector_count`
  is 0.
- `MK_IRQ_BIND_MSIX` takes a run of 1 to 64 vectors, no more than the
  MSI-X table of the device holds, programmed from entry 0; `irq_source` is 0. Grant ids and
  vectors of the run are the base plus `i`.
- `MK_IRQ_BIND_MSI` takes one MSI vector, for a function without MSI-X.

A device holds one MSI or MSI-X bind at a time: the MSI-X and MSI validators
answer a second one with `AlreadyBound`, which is -16
([`src/hardware/broker/irq/validate/msix.rs:69-71`](../../src/hardware/broker/irq/validate/msix.rs#L69-L71 "AlreadyBound"),
`src/hardware/broker/irq/validate/msi.rs:43-44`).

The broker pool holds 64 vectors, `BROKER_VEC_COUNT`
([`src/arch/x86_64/interrupt/broker/vectors.rs:41`](../../src/arch/x86_64/interrupt/broker/vectors.rs#L41 "BROKER_VEC_COUNT")). `bind` checks the claim and
epoch and picks the path from the flags
([`src/hardware/broker/irq/bind/bind.rs:38-54`](../../src/hardware/broker/irq/bind/bind.rs#L38-L54 "bind")). A bind fails with -1 on a line
the kernel keeps for itself (`ReservedGsi`), -16 on a line another grant holds
and -12 when no vector is free
(`src/syscall/microkernel/irq/errno_map.rs:37-42`).

When the interrupt fires, `on_vector` masks an INTx line at the IO-APIC, bumps
the sequence counter of the grant, wakes a waiting driver and sends EOI
([`src/hardware/broker/irq/dispatch.rs:32-73`](../../src/hardware/broker/irq/dispatch.rs#L32-L73 "on_vector")). The driver then uses one of
these:

- `mk_irq_wait(grant_id, last_seq, timeout_ms, out_seq)` sleeps until the
  counter moves past `last_seq`. Grant 0 waits on every grant the caller holds.
  Timeout 0 means `DEFAULT_WAIT_MS`, 100 ms
  ([`src/syscall/microkernel/irq/wait.rs:30-58`](../../src/syscall/microkernel/irq/wait.rs#L30-L58 "sys_irq_wait")). It returns
  `MK_IRQ_WAIT_TIMED_OUT` (1) when it slept out the whole timeout with the
  counter unmoved, 0 otherwise, and callers loop because early wakes are part of
  the contract (`userland/libc/src/broker/irq_wait.rs:22-44`).
- `mk_irq_poll(grant_id, out)` reads the counter and an overflow count without
  sleeping, through the broker `poll`
  ([`src/hardware/broker/irq/poll.rs:27-35`](../../src/hardware/broker/irq/poll.rs#L27-L35 "poll")).
- `mk_irq_ack(grant_id)` unmasks an INTx line once the driver has cleared the
  status of the device; for MSI and MSI-X `ack_grant` changes nothing
  ([`src/hardware/broker/irq/release/ack.rs:27-44`](../../src/hardware/broker/irq/release/ack.rs#L27-L44 "ack_grant")).

`mk_irq_unbind(grant_id)` gives the grant back.

## Release

`mk_device_release(device_id)` ends the claim. `sys_device_release` hands it
to the broker `give_back`
([`src/syscall/microkernel/device.rs:52-62`](../../src/syscall/microkernel/device.rs#L52-L62 "sys_device_release")),
which retires the claim first, stops the device mastering the bus with
`quiesce_held_device`, tears down the MMIO, IRQ, DMA and PIO grants on it, and
drops the claim last
([`src/hardware/broker/give_back.rs:28-36`](../../src/hardware/broker/give_back.rs#L28-L36 "give_back")).
The broker `release` turns bus mastering off again and, on the last release of
the claim, detaches the device from the domain of the capsule
([`src/hardware/broker/claim/release.rs:50-60`](../../src/hardware/broker/claim/release.rs#L50-L60 "release")).

A driver that exits or crashes loses the same things. The exit path calls
`release_all_for_pid` and the IRQ, DMA and PIO equivalents for the dying process
(`src/process/exit/teardown.rs:52-55`).
