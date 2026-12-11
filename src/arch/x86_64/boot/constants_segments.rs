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

//! Boot aliases for the GDT segment selectors: kernel and user code and
//! data, and the TSS selector, taken from the `gdt` module.

pub const KERNEL_CS: u16 = crate::arch::x86_64::gdt::SEL_KERNEL_CODE;
pub const KERNEL_DS: u16 = crate::arch::x86_64::gdt::SEL_KERNEL_DATA;
pub const USER_CS: u16 = crate::arch::x86_64::gdt::SEL_USER_CODE;
pub const USER_DS: u16 = crate::arch::x86_64::gdt::SEL_USER_DATA;
pub const TSS_SEL: u16 = crate::arch::x86_64::gdt::SEL_TSS;
