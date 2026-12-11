// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! `init_core_systems`: the x86_64 early bring-up order: serial, time
//! anchor, CPU and ACPI tables, APIC and preemption timer, interrupts,
//! memory encryption, PCI, the boot seed and the platform baseline.

use crate::bus;
use crate::sys::{apic, serial};

use super::acpi_tables::init_acpi_tables;
use super::cpu_tables::init_cpu_tables;

pub fn init_core_systems() {
    serial::init();
    serial::println(b"[NONOS] Kernel entry - SSE enabled");
    crate::arch::x86_64::time::timer::init_boot_time();
    // Anchor elapsed time here, before anything can ask for it. The call above
    // still sets up the clocks of the PC; this latches the counter reading and
    // rate that crate::time measures every duration from.
    crate::time::anchor();
    crate::sys::timer::tsc::init_default();
    crate::sys::bench::mark(b"kernel_entry");
    init_cpu_tables();
    init_acpi_tables();
    apic::init();
    serial::println(b"[NONOS] APIC initialized");
    // Ensure a halted core keeps receiving LAPIC timer ticks (C1E on
    // laptops otherwise gates the timer clock and freezes the scheduler
    // tick the moment the CPU idles) before the timer is armed.
    crate::arch::x86_64::interrupt::apic::idle_timer::init();
    if crate::arch::x86_64::interrupt::apic::preemption::install_on_bsp().is_err() {
        crate::boot::stop("preemption timer install failed", "LAPIC timer");
    }
    serial::println(b"[NONOS] Preemption timer armed");
    crate::sys::bench::mark(b"kernel_timer_ready");
    // PS/2 input + IRQ wiring belongs to the legacy tree. The
    // microkernel boot path does not bring up keyboard/mouse rings;
    // input is owned by future capsule migration (input capsule).
    crate::arch::interrupt::sti();
    serial::println(b"[NONOS] Interrupts enabled");
    super::super::init_memory_encryption();
    bus::pci::init();
    serial::println(b"[NONOS] PCI enumerated");
    crate::sys::bench::mark(b"kernel_pci_ready");
    /*
     * The IOMMU probe used to run here, on the argument that it needs the
     * DMAR bases from the ACPI parse and an MMIO mapper able to hand out a
     * register window. The first half was right and the second was not: the
     * mapper needs the paging manager, and `init_unified_vm` does not bring
     * that up until well after this function has returned. So the probe
     * failed with "register window not mappable" on every boot and DMA was
     * left unrestricted, on hardware as much as under QEMU. It runs from
     * `microkernel_init` now, after paging.
     */
    // The baseline draws the boot nonce and the token signing key, which
    // fail closed on an unseeded RNG, so the seed of the bootloader goes in first.
    crate::entry::security::apply_boot_seed();
    crate::kernel_core::init::init_platform_baseline();
    crate::sys::bench::mark(b"kernel_core_ready");
}
