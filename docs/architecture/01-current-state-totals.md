# Current state: totals and the per-module table

The line totals of `src/`, the size of each top-level module, and the ways into ring 0.

## Totals

| Measure | Value |
|---|---:|
| `*.rs` and `*.S` files under `src/` | 7,676 (7,648 `.rs`, 28 `.S`) |
| Physical lines | 396,916 |
| Code lines (blank and comment lines removed) | 209,644 |
| Physical lines in files not gated to another architecture, that is, the x86_64 release build (all but class X; this includes the 382 lines of three files no `mod.rs` declares) | 349,816 |
| Code lines compiled for x86_64 | 186,747 |
| Physical lines no live path reaches, or reaches with no effect, by grep (class D, destinations "dead", "inert" and "uncompiled") | 64,964 |
| System calls published in `abi/syscalls.toml` and routed | 196 |

About one line in six of `src/` is dead or inert. A further 47,100 lines are not compiled for x86_64, the only release target (`src/lib.rs:32-36`): `arch/aarch64`, `arch/riscv64` and `arch/fdt` (44,198), the aarch64 and riscv64 interrupt binding under `hardware/broker/irq` (1,624), the non-x86 handoff readers and stubs such as `src/process/foreign_absent*.rs`.

## Per module

phys and code are line counts; K, R, U, D and X split the phys lines by outcome class.

| module | phys | code | files | K | R | U | D | X |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| arch | 112764 | 58738 | 2228 | 33923 | 18536 | 3752 | 11755 | 44798 |
| hardware | 55041 | 27177 | 1126 | 16189 | 11018 | 22205 | 3936 | 1693 |
| memory | 30306 | 15849 | 664 | 20285 | 2193 | 0 | 7828 | 0 |
| security | 24340 | 12535 | 453 | 3055 | 1166 | 14141 | 5978 | 0 |
| crypto | 23749 | 14985 | 336 | 3797 | 0 | 11547 | 8405 | 0 |
| userspace | 22452 | 11526 | 481 | 0 | 0 | 22091 | 361 | 0 |
| syscall | 22331 | 11408 | 448 | 12995 | 2613 | 5593 | 1094 | 36 |
| fs | 21927 | 13270 | 336 | 0 | 0 | 9147 | 12709 | 71 |
| process | 19572 | 10722 | 315 | 10618 | 6899 | 0 | 1819 | 236 |
| elf | 11459 | 6199 | 290 | 0 | 0 | 4155 | 7304 | 0 |
| kernel_core | 10127 | 4835 | 198 | 2509 | 7402 | 0 | 216 | 0 |
| drivers | 8075 | 4926 | 121 | 7196 | 0 | 0 | 879 | 0 |
| sys | 7587 | 3432 | 173 | 5203 | 941 | 618 | 825 | 0 |
| smp | 5274 | 2489 | 90 | 5216 | 0 | 0 | 0 | 58 |
| interrupts | 5236 | 2627 | 112 | 5236 | 0 | 0 | 0 | 0 |
| capabilities | 3733 | 2209 | 72 | 1327 | 0 | 0 | 2406 | 0 |
| boot | 3720 | 1994 | 70 | 3044 | 0 | 0 | 468 | 208 |
| services | 2770 | 1237 | 53 | 0 | 0 | 2770 | 0 | 0 |
| ipc | 2291 | 1340 | 30 | 1511 | 0 | 0 | 780 | 0 |
| bus | 1181 | 634 | 22 | 0 | 1181 | 0 | 0 | 0 |
| log | 1091 | 598 | 21 | 1091 | 0 | 0 | 0 | 0 |
| usercopy | 896 | 428 | 19 | 896 | 0 | 0 | 0 | 0 |
| context | 304 | 156 | 5 | 0 | 0 | 0 | 304 | 0 |
| (crate root) | 216 | 147 | 2 | 216 | 0 | 0 | 0 | 0 |
| time | 215 | 59 | 5 | 215 | 0 | 0 | 0 | 0 |
| entry | 167 | 77 | 4 | 167 | 0 | 0 | 0 | 0 |
| sched | 92 | 47 | 2 | 92 | 0 | 0 | 0 | 0 |

## How the kernel is entered

- **Boot.** The live sequence is `src/boot/main/core_init/`: CPU tables, logging and the IDT (`src/boot/main/core_init/cpu_tables.rs:47-48`), the SYSCALL MSRs (`src/boot/main/core_init/cpu_tables.rs:31`), ACPI (`src/boot/main/core_init/acpi_tables.rs:29`) and PCI (`src/boot/main/core_init/init_core_systems.rs:56`). Then `kernel_core::init` brings up memory (`src/kernel_core/init/entry/init_vm_and_protection.rs:28`), SMP (`src/kernel_core/init/entry/init_core_services.rs:48`), DMA protection (`src/kernel_core/init/entry/init_dma_protection.rs:51`), the device broker (`src/kernel_core/init/platform/hardware_broker.rs:24-31`) and the bootloader verdict (`src/kernel_core/init/entry/microkernel_main.rs:30`).
- **Init.** Init is kernel code. `microkernel_main` creates a process named `init` ([`src/kernel_core/init/entry/microkernel_main.rs:47`](../../src/kernel_core/init/entry/microkernel_main.rs#L47 "guard")), gives it an address space and a kernel stack, and calls `crate::userspace::run_init()` as an ordinary function ([`src/userspace/init/entry.rs:21`](../../src/userspace/init/entry.rs#L21 "run_init")). There is no transition to ring 3: the whole spawn plan and supervisor run at CPL 0 under the init pid.
- **System calls.** `SYSCALL` lands in `src/arch/x86_64/asm/syscall.S`, then `src/arch/x86_64/syscall/manager/entry.rs`. A number the table does not know goes to the foreign-process redirect ([`src/userspace/init/entry.rs:21`](../../src/userspace/init/entry.rs#L21 "run_init")); a known one goes through the capability contract ([`src/userspace/init/entry.rs:21`](../../src/userspace/init/entry.rs#L21 "run_init"), [`src/userspace/init/entry.rs:21`](../../src/userspace/init/entry.rs#L21 "run_init")). [02-syscall-surface-today.md](02-syscall-surface-today.md) has the detail.
- **Interrupts.** The live IDT is `src/interrupts/idt` (`src/boot/main/core_init/cpu_tables.rs:48`); device interrupts brokered to userland arrive at [`src/arch/x86_64/interrupt/broker/isr/gate.rs:35`](../../src/arch/x86_64/interrupt/broker/isr/gate.rs#L35 "on_vector").
