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

//! `raw_in8`: the x86 `in al, dx` port read behind a broker PIO grant.

/// # Safety
/// `port` lies in a port grant the broker resolved for this access.
#[inline]
pub(in super::super::super) unsafe fn raw_in8(port: u16) -> u8 {
    let v: u8;
    // SAFETY: one IN or OUT on a port inside the broker grant (the contract of this function);
    // it touches no memory.
    unsafe {
        core::arch::asm!("in al, dx", in("dx") port, out("al") v, options(nostack, preserves_flags))
    };
    v
}
