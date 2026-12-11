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
//! The dot-product table: SDOT adds four byte products into each 32-bit
//! lane in one instruction.

use core::arch::aarch64::{int32x4_t, int8x16_t};

#[target_feature(enable = "neon,dotprod")]
#[inline]
pub(super) fn dot(mut acc: int32x4_t, w: int8x16_t, a: int8x16_t) -> int32x4_t {
    // SAFETY: SDOT reads two vectors and adds into a third, nothing else.
    // This is inlined only into the functions of this table, compiled with the
    // extension and reached once `kernels` knows the CPU has it.
    unsafe {
        core::arch::asm!("sdot {0:v}.4s, {1:v}.16b, {2:v}.16b", inout(vreg) acc, in(vreg) w,
            in(vreg) a, options(pure, nomem, nostack));
    }
    acc
}

super::arm_table::arm_table!(DOT, tide_abi::CpuClass::ArmDot, "neon,dotprod", dot, None);
