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

//! `init_broker_irq_routing`: installs the routes carrying device interrupts
//! to a CPU (IO-APIC from ACPI on x86_64, the MSI controller on aarch64)
//! and returns how many; riscv64 installs none here.

/// Program the routes that carry device interrupts to a CPU, and report how
/// many were installed.
///
/// x86_64 reads the ACPI tables and fills in IO-APIC redirection entries, so the
/// count is the work done. the lines of aarch64 were routed when the GIC came up;
/// what is left is the MSI controller, whose tables need memory that did not
/// exist then. Without one PCI keeps INTx, which is not a failed stage.
/// riscv64 lines go through the PLIC, which the boot started or stopped
/// on (`riscv64::boot::init`); each is enabled when its device is claimed,
/// and there is no MSI controller driver yet, so none is installed here.
pub(crate) fn init_broker_irq_routing() -> Result<usize, ()> {
    #[cfg(target_arch = "x86_64")]
    {
        let routed = crate::arch::x86_64::interrupt::ioapic::init_from_acpi();
        // The entries of the IO-APIC exist from here, and not at the broker
        // seeding, so the SCI line of the power button can be masked only now.
        match routed {
            Ok(_) => crate::hardware::broker::acpi::arm_power_button(),
            Err(()) => crate::sys::serial::println(
                b"[ACPI] power button: not armed, as device interrupts are not routed; use Power Off in the desktop's menu",
            ),
        }
        return routed;
    }

    #[cfg(target_arch = "aarch64")]
    return Ok(crate::arch::aarch64::gic::msi::bring_up_and_report());

    #[cfg(target_arch = "riscv64")]
    return if crate::arch::riscv64::plic::plic_present() { Ok(0) } else { Err(()) };

    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64", target_arch = "riscv64")))]
    return Err(());
}
