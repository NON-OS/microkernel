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

//! Whether the firmware lists the processors. On x86_64 only the MADT lists
//! them, and a firmware may leave it out; aarch64 and riscv64 boot from a
//! device tree, which always lists them. And what leaves some of them off.

#[cfg(target_arch = "x86_64")]
pub(crate) fn firmware_lists_cpus() -> bool {
    !super::x86_64::acpi::processors().is_empty()
}

#[cfg(not(target_arch = "x86_64"))]
pub(crate) fn firmware_lists_cpus() -> bool {
    true
}

/// How many CPUs kernel setup lets run, and whether this build starts any
/// beside the boot CPU. Both are asked on x86_64 alone.
#[cfg(target_arch = "x86_64")]
pub(crate) fn cpu_limits() -> (usize, bool) {
    (crate::boot::handoff::setup().cores(usize::MAX), cfg!(feature = "nonos-smp"))
}

#[cfg(not(target_arch = "x86_64"))]
pub(crate) fn cpu_limits() -> (usize, bool) {
    (usize::MAX, true)
}
