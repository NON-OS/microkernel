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

//! Boot state accessors: `boot_tsc`, `increment_exception_count` and
//! `kernel_stack`, each a thin call into the boot `state` or the GDT.

use super::state;

#[inline]
pub fn boot_tsc() -> u64 {
    state::get_boot_tsc()
}

#[inline]
pub fn increment_exception_count() {
    state::increment_exception_count()
}

#[inline]
pub fn kernel_stack() -> u64 {
    crate::arch::x86_64::gdt::get_kernel_stack(0).unwrap_or(0)
}
