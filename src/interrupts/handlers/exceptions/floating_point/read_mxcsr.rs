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

//! `read_mxcsr`: reads the SSE control and status register with STMXCSR.

pub(crate) fn read_mxcsr() -> u32 {
    let mut mxcsr: u32 = 0;
    // SAFETY: STMXCSR writes four bytes to the local `mxcsr`, live and
    // exclusively borrowed for the instruction.
    unsafe {
        core::arch::asm!("stmxcsr [{}]", in(reg) &mut mxcsr as *mut u32, options(nostack));
    }
    mxcsr
}
