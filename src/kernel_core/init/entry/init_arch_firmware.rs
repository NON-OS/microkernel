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

//! `init_arch_firmware`: on x86-64 indexes the ACPI and SMBIOS tables from
//! the stored handoff; aarch64 and riscv64 already read their device tree.

use crate::boot::handoff::{ArchSpecificHandoff, KernelHandoff};

// Firmware tables (ACPI/SMBIOS on x86_64; DTB on aarch64/riscv64) are
// arch-specific. Same shape as the memory/framebuffer downcast.
pub(super) fn init_arch_firmware(handoff: &KernelHandoff) {
    match handoff.arch {
        // The firmware index is kept for the life of the kernel, so it is taken
        // from the stored handoff (those of init_handoff, 'static), the same table
        // `v1` borrows for this call only.
        ArchSpecificHandoff::X86_64 { .. } => {
            if let Some(h) = crate::boot::handoff::get_handoff() {
                crate::boot::firmware::init(&h.firmware);
            }
        }
        // The aarch64 firmware table is the DTB, and the boot path walked it
        // into `BootInfo` before kernel-core started: console, GIC, timer and
        // memory all came from there. There is no second pass to run.
        #[cfg(target_arch = "aarch64")]
        ArchSpecificHandoff::Aarch64 { .. } => {}
        // The same on riscv64: its boot path read the device tree first.
        #[cfg(target_arch = "riscv64")]
        ArchSpecificHandoff::Riscv64 { .. } => {}
    }
}
