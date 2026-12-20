# `cfg(target_arch)` baseline notes: the shrink track

This page records each step of the shrink track and the arms the file did not record.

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
