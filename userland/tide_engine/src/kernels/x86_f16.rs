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
//! The K-quant blocks' f16 multipliers widened by F16C, for the x86 row
//! kernels. Widening f16 to f32 is exact; F16C sets a signalling NaN
//! quiet bit where `f16_to_f32` keeps it, but the first multiply quiets it
//! either way, so the output of a row is that of the scalar class.

use core::arch::x86_64::*;

/// The two multipliers of Q4_K, `q4_k::multipliers`' values.
#[target_feature(enable = "f16c")]
pub(super) fn q4_k_multipliers(w: &[u8]) -> (f32, f32) {
    let both = u32::from_le_bytes([w[0], w[1], w[2], w[3]]);
    let f = _mm_cvtph_ps(_mm_cvtsi32_si128(both as i32));
    (_mm_cvtss_f32(f), _mm_cvtss_f32(_mm_shuffle_ps::<1>(f, f)))
}

/// Q6_K multiplier, `q6_k::multiplier` value.
#[target_feature(enable = "f16c")]
pub(super) fn q6_k_multiplier(w: &[u8]) -> f32 {
    let h = u16::from_le_bytes([w[208], w[209]]);
    _mm_cvtss_f32(_mm_cvtph_ps(_mm_cvtsi32_si128(h as i32)))
}
