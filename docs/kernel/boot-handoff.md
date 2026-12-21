# Boot handoff and kernel init

How control passes from the NONOS bootloader to the x86_64 kernel, what the kernel checks before it trusts what it was given, and the order it brings itself up in until the first [capsule](../overview/glossary-boot-root-record.md#capsule) runs.

## Parts

- [The last steps of the bootloader, the handoff structure and what the kernel checks](boot-handoff-structure.md)
- [Kernel entry, core systems, microkernel init, the first capsule, and limits](boot-handoff-init.md)

## See also

- [Memory and paging](memory-and-paging.md)
- [Frame allocator](frame-allocator.md)
- [Scheduler and SMP](scheduler-and-smp.md)
- [Timers](timers.md)
- [Logging](logging.md)
- [Panic and boot stop](panic-and-boot-stop.md)
- [PCI and ACPI](pci-and-acpi.md)
- [Boot modes](../install/boot-modes.md)
- [Boot chain and signatures](../security/boot-chain-and-signatures.md)
- [x86_64](../architectures/x86_64.md)
- [Interrupts: legacy PIC, APIC front and early IDT](interrupts-pic-apic-early-idt.md) and [Kernel entry helpers and module roots](kernel-entry-module-roots.md)
