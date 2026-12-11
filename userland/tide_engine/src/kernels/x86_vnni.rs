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
//! AVX-512 VNNI: The four byte products of Q8_0 summed into each i32 lane by
//! one instruction (vpdpbusd) on 256 bits. Its K-quants are those of AVX-512BW,
//! and the Q4_K rows of a wave take the split sums of the AMX kernel formed by
//! vpdpbusd on 512 bits (`x86_vnni_k`).

use core::arch::x86_64::{__m256i, _mm256_dpbusd_epi32, _mm256_setzero_si256, _mm256_sign_epi8};

/// Signed bytes' products, four to an i32 lane, in one vpdpbusd on 256
/// bits: the magnitude of the weight, at most 128, as the unsigned operand and
/// its sign moved onto the activation. The four products sum in 32 bits,
/// with no 16-bit step to saturate.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c")]
fn signed256(w: __m256i, a: __m256i) -> __m256i {
    _mm256_dpbusd_epi32(_mm256_setzero_si256(), _mm256_sign_epi8(w, w), _mm256_sign_epi8(a, w))
}

super::x86_wide::wide_class!(
    "avx512f,avx512bw,avx512vl,avx512vnni,avx2,f16c",
    tide_abi::CpuClass::X86Vnni,
    VNNI,
    Some(super::x86_vnni_k::rows),
    Some(super::x86_vnni_k::rows_by_act)
);
