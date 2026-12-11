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

//! `clear_debug_status`: writes zero to DR6 once the #DB handler has read
//! the debug status bits.

pub(crate) fn clear_debug_status() {
    // SAFETY: a MOV to DR6 at ring 0 only clears the debug status bits the
    // #DB handler has just read; no memory is touched.
    unsafe {
        core::arch::asm!("mov dr6, {}", in(reg) 0u64, options(nomem, nostack));
    }
}
