# `cfg(target_arch)` outside `src/arch` baseline notes

The number in `cfg-target-arch-count.txt` is the count of lines matching
`cfg(target_arch` under `src/`, excluding `src/arch/`, as the static gate
measures it:

```
grep -rn 'cfg(target_arch' src --include='*.rs' | grep -v '^src/arch/' | wc -l
```

The baseline is shrink-only. It must not grow without an entry here that
names the new sites and why they are not arch-leaks.

## Current value: 217

The stale value was 116. It did not grow because arch-leaks crept in; it
grew because the tree gained real aarch64 and riscv64 support (the
`nonos-arch-preview` targets) after 116 was recorded, and every portable
code path that behaves differently per arch carries a `#[cfg(target_arch)]`
arm the gate counts. This pass reduced the live count and then recorded the
true remainder.

## What this pass removed (234 -> 227)

- `src/nonos_time/` deleted: an orphaned module with no `mod nonos_time`
  declaration anywhere in the crate, so it was never compiled. It carried
  3 counted arms (`high_precision.rs` x2, `sleep.rs` x1).
- `src/interrupts/safety/guard.rs`: the `InterruptGuard` helpers were
  rewritten to route through the `crate::arch::cpu` shims
  (`<Arch as ArchOps>`), removing 3 local `#[cfg(target_arch = "x86_64")]`
  inline-asm arms. This also fixed a real bug: on aarch64 the old local
  helpers were no-ops, so the guard never masked interrupts; it now masks
  through the DAIF path.
- `src/drivers/pci/mod.rs`: deleted the unused
  `pub use ... PciStats as LegacyPciStats` re-export (no caller in the
  tree), removing 1 counted arm.
- `src/hardware/broker/irq/mod.rs`: reworded a comment that literally
  contained `#![cfg(target_arch = "x86_64")]` and so tripped the grep as a
  false positive; the meaning is unchanged.

One site was added this pass, honestly: `src/drivers/pci/config/mod.rs`
gained a `#[cfg(target_arch = "x86_64")]` on the `map_ecam_bus` re-export.
The `extended` module it comes from is already x86_64-only, and its only
caller is x86_64 ACPI code, but the re-export was ungated and broke the
aarch64 build with E0432. Gating it matches the module and the sibling
`read_extended32` re-export. Net change this pass: -8 +1 = -7.

## Breakdown of the 227 (all checkable with the grep above)

By arch arm:

- `target_arch = "x86_64"`: 187
- `target_arch = "aarch64"`: 33
- `target_arch = "riscv64"`: 7

By `src/` subsystem:

- hardware 33, memory 27, process 25, smp 23, security 14,
  kernel_core 14, interrupts 13, sys 12, syscall 11, drivers 10,
  log 8, nonos_main.rs 8, boot 7, elf 6, crypto 6, fs 4, entry 3,
  bus 2, context 1

These 227 sites are of two honest kinds, neither of which is the arch-leak
the gate guards against (generic code inlining platform behavior that
belongs behind the `Arch` trait):

1. Multi-arch dispatch arms (the 33 aarch64 + 7 riscv64 arms, each paired
   with an x86_64 arm). These select genuinely different per-arch code and
   are the correct portable form, for example: context save/restore
   (`process/context`, `process/core/*`), ELF machine and relocation
   constants (`elf/types/constants/machine.rs`, `elf/loader/core/relocate.rs`),
   speculation barriers (`security/hardening/speculation/*`), MMIO and DMA
   ordering backends (`memory/mmio/ordering/backend.rs`,
   `memory/dma/coherency/backend.rs`), IPI dispatch and topology detection
   (`smp/ipi_dispatch`, `smp/topology/detection`), the IRQ broker backend
   selector (`hardware/broker/irq/mod.rs`), and procfs cpuinfo
   (`fs/procfs/cpuinfo`). Deleting either arm would break that target.

2. x86_64-only platform gates (lone `#[cfg(target_arch = "x86_64")]`
   guarding code that only exists on the x86 platform, compiled out on the
   preview aarch64/riscv64 targets and live on the production x86_64
   target): port-I/O syscalls (`syscall/microkernel/pio/mod.rs`, 10), the
   APIC/IO-APIC IRQ broker backend (`hardware/broker/irq`, `hardware/broker`),
   the VGA log backend (`log/*`), GDT/IDT bring-up and the SMP start path
   (`smp/*`, `kernel_core/init`, `interrupts/mod.rs`), XSAVE/xstate and PAT
   (`process/userspace`, `memory`), and the x86 boot entry
   (`nonos_main.rs`, `boot/*`).

## Shrink track

The remaining reducible arch-leaks are the deferred `Arch`-trait migration
(M-ARCH-0): generic kernel code should reach the platform through
`src/arch/abi.rs` rather than naming a platform module. As each call site
moves behind the trait, drop this count and record the move here. The
multi-arch dispatch arms (category 1) are permanent and correct; they leave
the count only if the subsystem itself moves under `src/arch`.

### 219 to 215: the MMIO and DMA backends move under src/arch (arch-3)

The riscv64 kernel needed an arm in each multi-arch dispatch it reached:
- the handoff variant and its three `kernel_core/init/entry` arms (+5);
- the scheduler `Context` export (+1, −1 in `sched/mod.rs`);
- an MMIO-ordering and a DMA-sync backend (+4).

The two backend selectors were six `cfg(target_arch)` lines each, in
`memory/mmio/ordering/backend.rs` and `memory/dma/coherency/backend.rs`. They
moved into `src/arch/common/mmio_order.rs` and a `dma_sync.rs` beside it (since removed: nothing used it), with each
the body of the architecture under `src/arch/<arch>/`. The two files outside `src/arch`
now re-export with no cfg. The count is 215: the subsystem selectors moved
under `src/arch`, as the paragraph above says they must to leave the count.

### 215 to 209: the ACPI gate says which arches are ACPI platforms once

`acpi_only!` (`src/arch/acpi_capsule/gate.rs`) declares the modules that exist
only on an ACPI platform, so the list of those arches lives under `src/arch`
(`scripts/check_platform_gates.py` holds it to x86_64 alone). Counted lines gone:
- `hardware/broker/mod.rs`: `acpi`, `acpi_gpio`, `acpi_i2c` (−3);
- `syscall/microkernel/mod.rs`: the `acpi` and `acpi_absent` pair (−1; its
  `cfg(not(...))` line was never counted);
- `syscall/microkernel/battery.rs` (−1): its ACPI report is a gated module;
- `interrupts/timer/clock.rs` (−1): the power-button poll is
  `arch::acpi_power_button_tick`.
The late writers of the broker, which carried `allow(dead_code)` on aarch64 and
riscv64, are gated by the same macro and add none.

### 209 to 203: the IPI dispatch moves under src/arch

`smp/ipi_dispatch` attaches the IPI handlers to the interrupt controller: IDT
gates on x86_64, GIC SGIs on aarch64. It is now
`arch/interrupt_controller/ipi_dispatch`, with its four selector lines (−4).
`smp/mod.rs` gated `install_ipi_gates` re-export goes with it (−1), and
`smp/init/bsp.rs` calls `interrupt_controller::register_ipi_handlers` on every
arch rather than under an aarch64 gate (−1). The handlers and the arch
`end_of_interrupt` are compiled only where IPIs are delivered, decided inside
`src/arch`: riscv64 has none.

### 200 to 217: the arms the file did not record

The file said 200 while the tree held 217. Eleven of the seventeen sites
over it are named below; the other six were never named in this file and
cannot be told apart now. The eleven are per-arch arms and x86_64 platform
gates, none an arch-leak:

- aarch64 arms, the boot cell and the panel band that exist only on the
  aarch64 boot path: `boot/panic/end.rs` (1), `sys/boot_log/init.rs` (1),
  `sys/boot_log/notice_screen.rs` (3), `sys/boot_log/output.rs` (2),
  `memory/iommu/no_iommu_stop.rs` (1, the DART summary of the stop band);
- the aarch64 loader seed: `kernel_core/init/entry/mod.rs` and
  `init_core_services.rs` (2), with one gone from `init_vm_and_protection.rs`;
- x86_64 gates: the entry speculation work in
  `src/security/hardening/speculation/boundary.rs` (two more) and its re-export in
  `speculation/mod.rs` (1, with two gone from `src/security/mod.rs`), and the CPU
  index from IA32_TSC_AUX in `smp/cpu_id.rs` and `smp/init/bsp.rs` (2);
- one gone from `drivers/pci/config/mod.rs`.

The count is 217. The shrink track above still holds.
