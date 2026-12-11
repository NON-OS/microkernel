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

//! `clear_simd_exception`: clears the six MXCSR exception flags and loads
//! the result back with LDMXCSR.

use super::read_mxcsr::read_mxcsr;

pub(crate) fn clear_simd_exception() {
    let mut mxcsr = read_mxcsr();
    mxcsr &= !0x3F;
    // SAFETY: LDMXCSR reads the local `mxcsr`, live for the instruction, and
    // only clears the six exception flags read back a moment ago.
    unsafe {
        core::arch::asm!("ldmxcsr [{}]", in(reg) &mxcsr as *const u32, options(nostack));
    }
}
