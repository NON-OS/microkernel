# Interrupts: legacy PIC, APIC front and early IDT

This page covers the x86_64 8259 PIC module, the local APIC front of the interrupt layer, and the early IDT the boot CPU loads before the full one; part of [The kernel](README.md). The full IDT, the vectors and the tick are in [interrupts](../internals/interrupts.md).

## Boot order

`init_core_systems` sets interrupts up on the boot CPU in this order, with interrupts off until the last step:

| Step | Call | Cite |
|---|---|---|
| 1 | GDT, then the SYSCALL registers | [`src/boot/main/core_init/cpu_tables.rs:26-34`](../../src/boot/main/core_init/cpu_tables.rs#L26-L34 "init_cpu_tables") |
| 2 | the early IDT, `sys::idt::setup` | [`src/boot/main/core_init/cpu_tables.rs:40`](../../src/boot/main/core_init/cpu_tables.rs#L40 "setup") |
| 3 | the bootstrap heap, then the log | [`src/boot/main/core_init/cpu_tables.rs:43-47`](../../src/boot/main/core_init/cpu_tables.rs#L43-L47 "init_bootstrap") |
| 4 | the full IDT, `interrupts::init_idt` | [`src/boot/main/core_init/cpu_tables.rs:48`](../../src/boot/main/core_init/cpu_tables.rs#L48 "init_idt") |
| 5 | the ACPI tables | [`src/boot/main/core_init/init_core_systems.rs:38`](../../src/boot/main/core_init/init_core_systems.rs#L38 "init_acpi_tables") |
| 6 | `sys::apic::init`: local APIC, then I/O APIC, which masks the 8259 pair | [`src/boot/main/core_init/init_core_systems.rs:39`](../../src/boot/main/core_init/init_core_systems.rs#L39 "init") |
| 7 | the idle timer, then the preemption timer; a failed install is a boot stop | [`src/boot/main/core_init/init_core_systems.rs:44-47`](../../src/boot/main/core_init/init_core_systems.rs#L44-L47 "install_on_bsp") |
| 8 | `sti` | [`src/boot/main/core_init/init_core_systems.rs:53`](../../src/boot/main/core_init/init_core_systems.rs#L53 "sti") |

## The early IDT

`src/sys/idt` declares `setup` and `types` and re-exports `setup` ([`src/sys/idt/mod.rs:19-22`](../../src/sys/idt/mod.rs#L19-L22 "setup")). It holds a static table of 256 `IdtEntry` gates, each 16 bytes, packed in the x86_64 gate layout: offset low, selector, IST index, type and attributes, offset middle, offset high and a reserved word ([`src/sys/idt/types.rs:20-30`](../../src/sys/idt/types.rs#L20-L30 "IdtEntry"), [`src/sys/idt/types.rs:38-46`](../../src/sys/idt/types.rs#L38-L46 "IDT")). `IdtPtr` is the packed limit and base that `lidt` reads ([`src/sys/idt/types.rs:32-36`](../../src/sys/idt/types.rs#L32-L36 "IdtPtr")).

`setup` writes every one of the 256 gates with the address of `default_handler`, selector `0x08`, IST 0 and type `0x8E`, a present ring 0 interrupt gate, then loads the table with limit 4095 bytes ([`src/sys/idt/setup.rs:34-58`](../../src/sys/idt/setup.rs#L34-L58 "setup")). `default_handler` is a naked function holding only `iretq`, so no prologue moves the stack before the return pops the frame the CPU pushed ([`src/sys/idt/setup.rs:22-30`](../../src/sys/idt/setup.rs#L22-L30 "default_handler")).

The contract of `setup` is the boot CPU, once, with interrupts off ([`src/sys/idt/setup.rs:32-34`](../../src/sys/idt/setup.rs#L32-L34 "Safety")). The table lives only until `init_idt` loads the full one in step 4, and interrupts stay off throughout. A vector that pushes an error code would return to that code as its instruction pointer, which is why nothing may raise one in that window ([`src/sys/idt/setup.rs:22-26`](../../src/sys/idt/setup.rs#L22-L26 "error code")). `sys` re-exports `setup` as `idt_setup` ([`src/sys/mod.rs:40`](../../src/sys/mod.rs#L40 "idt_setup")).

## The 8259 PIC module

`src/interrupts/pic` names the two legacy controllers and the commands they take:

| Constant | Value | Cite |
|---|---|---|
| `MASTER_COMMAND`, `MASTER_DATA` | ports `0x20`, `0x21` | [`src/interrupts/pic/ports.rs:19-20`](../../src/interrupts/pic/ports.rs#L19-L20 "MASTER_COMMAND") |
| `SLAVE_COMMAND`, `SLAVE_DATA` | ports `0xA0`, `0xA1` | [`src/interrupts/pic/ports.rs:21-22`](../../src/interrupts/pic/ports.rs#L21-L22 "SLAVE_COMMAND") |
| `ICW1_INIT`, `ICW1_ICW4` | `0x10`, `0x01` | [`src/interrupts/pic/commands.rs:20-21`](../../src/interrupts/pic/commands.rs#L20-L21 "ICW1_INIT") |
| `ICW4_8086` | `0x01` | [`src/interrupts/pic/commands.rs:22`](../../src/interrupts/pic/commands.rs#L22 "ICW4_8086") |
| `EOI` | `0x20` | [`src/interrupts/pic/commands.rs:23`](../../src/interrupts/pic/commands.rs#L23 "EOI") |
| `MASTER_VECTOR_OFFSET`, `SLAVE_VECTOR_OFFSET` | vectors `0x20`, `0x28` | [`src/interrupts/pic/commands.rs:25-26`](../../src/interrupts/pic/commands.rs#L25-L26 "MASTER_VECTOR_OFFSET") |
| `MASTER_CASCADE_LINE`, `SLAVE_CASCADE_ID` | `0x04`, `0x02` | [`src/interrupts/pic/commands.rs:28-29`](../../src/interrupts/pic/commands.rs#L28-L29 "MASTER_CASCADE_LINE") |

It has three functions:

- `init` saves both masks, sends ICW1 with ICW4 to both chips, the vector offsets as ICW2, the cascade wiring as ICW3, 8086 mode as ICW4, and writes the saved masks back ([`src/interrupts/pic/init.rs:28-55`](../../src/interrupts/pic/init.rs#L28-L55 "init")).
- `set_mask(master, slave)` writes both mask bytes ([`src/interrupts/pic/mask.rs:23-29`](../../src/interrupts/pic/mask.rs#L23-L29 "set_mask")).
- `send_eoi(irq)` writes `EOI` to the slave for IRQ 8 and above, then always to the master ([`src/interrupts/pic/eoi.rs:26-38`](../../src/interrupts/pic/eoi.rs#L26-L38 "send_eoi")).

`pic/mod.rs` re-exports the three functions and every constant ([`src/interrupts/pic/mod.rs:26-33`](../../src/interrupts/pic/mod.rs#L26-L33 "send_eoi")), and `interrupts` re-exports them again, `init` as `init_pic` ([`src/interrupts/mod.rs:69-73`](../../src/interrupts/mod.rs#L69-L73 "init_pic")). No code in `src/` calls `init_pic` or this `set_mask`. The live path remaps and masks the pair in `disable_pic`, which `init_ioapic` runs first, so after step 6 every 8259 line is masked and the I/O APIC is the only delivery path ([`src/sys/apic/ioapic/init.rs:30-36`](../../src/sys/apic/ioapic/init.rs#L30-L36 "disable_pic"), [`src/sys/apic/ioapic/pic.rs:23-27`](../../src/sys/apic/ioapic/pic.rs#L23-L27 "disable_pic")). LINT0 of every local APIC also starts masked ([`src/arch/x86_64/interrupt/apic/plan.rs:201-204`](../../src/arch/x86_64/interrupt/apic/plan.rs#L201-L204 "LINT0")).

## The APIC front

`src/interrupts/apic` forwards to `crate::sys::apic` ([`src/interrupts/apic/mod.rs:20-26`](../../src/interrupts/apic/mod.rs#L20-L26 "is_enabled")):

- `init` calls `sys::apic::init`, which runs `init_local_apic` and then `init_ioapic` ([`src/interrupts/apic/init.rs:19-21`](../../src/interrupts/apic/init.rs#L19-L21 "init"), [`src/sys/apic/api.rs:28-31`](../../src/sys/apic/api.rs#L28-L31 "init_ioapic")). Both return at once when already done, so a second call does nothing ([`src/sys/apic/local/init.rs:29-32`](../../src/sys/apic/local/init.rs#L29-L32 "LAPIC_INIT")).
- `is_enabled` is `sys::apic::is_init`: both `LAPIC_INIT` and `IOAPIC_INIT` are set ([`src/interrupts/apic/query.rs:20-22`](../../src/interrupts/apic/query.rs#L20-L22 "is_enabled"), [`src/sys/apic/api.rs:33-35`](../../src/sys/apic/api.rs#L33-L35 "is_init")). `init_local_apic` and `init_ioapic` set those flags as their last step ([`src/sys/apic/local/init.rs:49`](../../src/sys/apic/local/init.rs#L49 "LAPIC_INIT"), [`src/sys/apic/ioapic/init.rs:54`](../../src/sys/apic/ioapic/init.rs#L54 "IOAPIC_INIT")).
- `send_eoi` counts one interrupt in the system totals of [process accounting](process-accounting.md), then writes the local APIC EOI register ([`src/interrupts/apic/eoi.rs:21-24`](../../src/interrupts/apic/eoi.rs#L21-L24 "send_eoi")). That write has no `LAPIC_INIT` guard ([`src/sys/apic/local/eoi.rs:23-34`](../../src/sys/apic/local/eoi.rs#L23-L34 "eoi")).

## Which EOI a handler sends

| Handler | IRQ line | Cite |
|---|---|---|
| timer trampoline | 0 | [`src/interrupts/isr/timer_trampoline/send_eoi.rs:20-28`](../../src/interrupts/isr/timer_trampoline/send_eoi.rs#L20-L28 "send_eoi") |
| keyboard | 1 | [`src/interrupts/handlers/irq/keyboard.rs:42-48`](../../src/interrupts/handlers/irq/keyboard.rs#L42-L48 "send_eoi") |
| mouse | 12 | [`src/interrupts/handlers/irq/mouse.rs:36-42`](../../src/interrupts/handlers/irq/mouse.rs#L36-L42 "send_eoi") |

Each sends the APIC EOI when `is_enabled` holds and the PIC EOI for its line otherwise. The brokered driver lines send the APIC EOI only ([`src/hardware/broker/irq/dispatch.rs:41`](../../src/hardware/broker/irq/dispatch.rs#L41 "send_eoi")). The LAPIC preemption tick uses the arch `send_eoi`, which also counts the interrupt ([`src/arch/x86_64/interrupt/apic/preemption/tick_handler.rs:37`](../../src/arch/x86_64/interrupt/apic/preemption/tick_handler.rs#L37 "send_eoi"), [`src/arch/x86_64/interrupt/apic/ops_core.rs:71`](../../src/arch/x86_64/interrupt/apic/ops_core.rs#L71 "bump_total")).

## Failure behaviour

None of these calls returns an error. `sys::idt::setup` and the PIC functions write ports and memory unconditionally. A failed preemption timer install in step 7 stops the boot with `preemption timer install failed` ([`src/boot/main/core_init/init_core_systems.rs:45-47`](../../src/boot/main/core_init/init_core_systems.rs#L45-L47 "preemption timer install failed")).

## Tests

No proof crate under `userland/` mounts `src/interrupts/pic`, `src/interrupts/apic` or `src/sys/idt`. The LINT0 and LINT1 plan in `plan.rs` is mounted by `userland/kernel_proofs/src/smp_bringup` ([`userland/kernel_proofs/src/smp_bringup/mod.rs:29-30`](../../userland/kernel_proofs/src/smp_bringup/mod.rs#L29-L30 "apic_plan")).
