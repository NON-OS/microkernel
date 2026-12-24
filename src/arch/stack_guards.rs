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

//! The stack guards a CPU started late arms in its own slot, and how many it
//! must have to go online. x86_64 keeps them beside its GDT and IST stacks;
//! aarch64 and riscv64 start their cores in src/arch, which arms its own.

#[cfg(target_arch = "x86_64")]
pub(crate) use super::x86_64::gdt::{arm_ap_guards, guards_per_cpu};
