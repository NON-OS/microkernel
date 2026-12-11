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
//! AVX-512BW: The byte products of Q8_0 by maddubs and pair sums by madd, as AVX2
//! forms them; the K-quants on 512-bit registers (`x86_wide_k`), and a
//! the batch of wave through the tile pass of AVX2 (`x86_avx2_tile`), which every
//! AVX-512BW CPU runs.

use core::arch::x86_64::{
    __m256i, _mm256_madd_epi16, _mm256_maddubs_epi16, _mm256_set1_epi16, _mm256_sign_epi8,
};

/// Signed bytes' products, four to an i32 lane, as AVX2 forms them: the
/// the sign of the weight moved onto the activation, so maddubs unsigned operand
/// is the magnitude of the weight, at most 128, and no pair sum saturates.
#[target_feature(enable = "avx512f,avx512bw,avx2,f16c")]
fn signed256(w: __m256i, a: __m256i) -> __m256i {
    let pairs = _mm256_maddubs_epi16(_mm256_sign_epi8(w, w), _mm256_sign_epi8(a, w));
    _mm256_madd_epi16(pairs, _mm256_set1_epi16(1))
}

super::x86_wide::wide_class!(
    "avx512f,avx512bw,avx2,f16c",
    tide_abi::CpuClass::X86Avx512,
    AVX512,
    Some(super::x86_avx2_tile::rows),
    Some(super::x86_avx2_out::rows_by_act)
);
