# The hardware broker: port I/O, PCI configuration and interrupts

Part of [The hardware broker](hardware-broker.md).

## Port I/O

On x86_64 a driver holding `Pio` can ask for a grant on an I/O port BAR of a claimed device. It never runs `in` or `out` itself: `MkPioRead` and `MkPioWrite` are carried out by the kernel, at widths 1, 2 and 4 bytes, against the grant table ([`src/hardware/broker/pio/types.rs:17-56`](../../src/hardware/broker/pio/types.rs#L17-L56 "MkPioWrite")). Other architectures have no port I/O and the calls return `ENOSYS`; `pio_absent` stands in there ([`src/hardware/broker/mod.rs:43-49`](../../src/hardware/broker/mod.rs#L43-L49 "holder")).

## PCI configuration

`MkPciConfigRead` needs `Driver` and the claim. `read` accepts widths 1, 2 and 4, aligned, inside the first 256 bytes ([`src/hardware/broker/pci/read.rs:25-51`](../../src/hardware/broker/pci/read.rs#L25-L51 "CONFIG_LIMIT")).

`MkPciConfigWrite` accepts few changes. In the Command register only Bus Master, Memory Space and Interrupt Disable may change, as `COMMAND_WRITABLE` says ([`src/hardware/broker/pci/command.rs:32-43`](../../src/hardware/broker/pci/command.rs#L32-L43 "writable")). In MSI-X Message Control only Enable and Function Mask may change, and otherwise only a few vendor bits for HD Audio controllers and the PCI Express completion timeout of a network controller, listed in `writable` ([`src/hardware/broker/pci/quirk_bits/writable.rs:27-43`](../../src/hardware/broker/pci/quirk_bits/writable.rs#L27-L43 "writable")). Any other offset, BARs, the interrupt line, the IDs and the capability pointers among them, `validate` refuses before the write reaches the bus ([`src/hardware/broker/pci/allowlist.rs:38-61`](../../src/hardware/broker/pci/allowlist.rs#L38-L61 "validate")).

## Interrupts

The routes are set up before any capsule starts: `init_broker_irq_routing` programs the IO-APIC from the ACPI tables on x86_64 and has nothing to do on aarch64, where the GIC is set up earlier ([`src/arch/init_broker_irq_routing.rs:31-48`](../../src/arch/init_broker_irq_routing.rs#L31-L48 "init_broker_irq_routing")). On x86_64 the broker owns 64 vectors, `BROKER_VEC_MIN` `0x81` to `BROKER_VEC_MAX` `0xC0` ([`src/arch/x86_64/interrupt/broker/vectors.rs:40-42`](../../src/arch/x86_64/interrupt/broker/vectors.rs#L40-L42 "BROKER_VEC_MAX")).

`MkIrqBind` needs `Irq` and the claim. The flags pick the path: 0 for a legacy INTx line, `BIND_MSI` 2 for MSI, `BIND_MSIX` 1 for MSI-X with a `vector_count` ([`src/hardware/broker/irq/types.rs:43-57`](../../src/hardware/broker/irq/types.rs#L43-L57 "vector_count")). For MSI-X the kernel programs the table itself and returns an `IrqBindResult` with a base grant id and vector; the driver derives the others as `grant_id + i` ([`src/hardware/broker/irq/types.rs:51-57`](../../src/hardware/broker/irq/types.rs#L51-L57 "IrqBindResult")). A line the kernel routes to itself, such as the keyboard vector, is refused, as `is_reserved` decides ([`src/hardware/broker/irq/reserved.rs:51-60`](../../src/hardware/broker/irq/reserved.rs#L51-L60 "is_reserved")).

When the vector fires, `on_vector` adds one to the counter of the grant, masks an INTx line at the IO-APIC, wakes the driver if it is waiting and sends the end of interrupt; it takes no locks and touches no IPC ([`src/hardware/broker/irq/dispatch.rs:32-73`](../../src/hardware/broker/irq/dispatch.rs#L32-L73 "on_vector")).

`MkIrqWait(grant_id, last_seq, timeout_ms, out)` sleeps until the counter moves past `last_seq` and writes the new count to `out`. A `grant_id` of 0 waits on every grant the caller holds, and a `timeout_ms` of 0 means `DEFAULT_WAIT_MS`, 100 ms ([`src/syscall/microkernel/irq/wait.rs:30-43`](../../src/syscall/microkernel/irq/wait.rs#L30-L43 "timeout_ms")). It returns 0 when the count moved or another wake came first, and 1 when it slept out the whole timeout, as `verdict` decides ([`src/syscall/microkernel/irq/timeout.rs:30-37`](../../src/syscall/microkernel/irq/timeout.rs#L30-L37 "verdict")). Spurious returns are part of the contract; the driver checks the count and waits again. `MkIrqAck` unmasks an INTx line again and does nothing for MSI and MSI-X, in `ack_grant` ([`src/hardware/broker/irq/release/ack.rs:27-44`](../../src/hardware/broker/irq/release/ack.rs#L27-L44 "ack_grant")).
