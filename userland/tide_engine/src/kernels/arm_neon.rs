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
//! The NEON table: byte pairs multiplied to 16 bits, then added in pairs.

use core::arch::aarch64::{int32x4_t, int8x16_t};

#[target_feature(enable = "neon")]
#[inline]
fn dot(acc: int32x4_t, w: int8x16_t, a: int8x16_t) -> int32x4_t {
    use core::arch::aarch64::{vget_low_s8, vmull_high_s8, vmull_s8, vpadalq_s16};
    // Every product of two i8 other than -128 * -128 fits an i16, and
    // activations never hold -128.
    let lo = vmull_s8(vget_low_s8(w), vget_low_s8(a));
    vpadalq_s16(vpadalq_s16(acc, lo), vmull_high_s8(w, a))
}

super::arm_table::arm_table!(NEON, tide_abi::CpuClass::ArmNeon, "neon", dot, None);
