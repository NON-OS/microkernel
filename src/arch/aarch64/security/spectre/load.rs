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

//! A load followed by CSDB, so no later instruction speculates on the value
//! under a mispredicted bounds check.

use core::arch::asm;

/// Loads `*ptr`, then a CSDB so no later instruction runs speculatively on
/// a value from a mispredicted bounds check before it.
///
/// # Safety
/// `ptr` is valid for a read of a `T` and aligned for it.
pub unsafe fn speculation_safe_load<T: Copy>(ptr: *const T) -> T {
    let value: T;
    // SAFETY: the read is the contract of this fn; CSDB only orders speculation
    // and touches no memory.
    unsafe {
        value = *ptr;
        asm!("csdb", options(nomem, nostack));
    }
    value
}
