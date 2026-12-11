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

//! `init_boot_memory`: sets up kernel memory from the boot handoff on
//! x86_64; other architectures do this on their own entry paths.

pub(crate) fn init_boot_memory(handoff: &crate::boot::handoff::BootHandoffV1) {
    #[cfg(target_arch = "x86_64")]
    crate::kernel_core::init::memory::init_memory(handoff);

    #[cfg(not(target_arch = "x86_64"))]
    let _ = handoff;
}
