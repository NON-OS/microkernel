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
//! AVX-512 VNNI: four byte products summed into each i32 lane by one
//! instruction, with no 16-bit step to saturate.

use core::arch::x86_64::{__m512i, _mm512_dpbusd_epi32, _mm512_mullo_epi32, _mm512_setzero_si512};

#[target_feature(enable = "avx512f,avx512bw,avx512vnni,avx2,f16c")]
fn plain(u: __m512i, a: __m512i) -> __m512i {
    _mm512_dpbusd_epi32(_mm512_setzero_si512(), u, a)
}

#[target_feature(enable = "avx512f,avx512bw,avx512vnni,avx2,f16c")]
fn scaled(u: __m512i, a: __m512i, quarter: [i16; 4]) -> __m512i {
    _mm512_mullo_epi32(plain(u, a), super::x86::quarters_epi32(quarter))
}

super::x86_wide::wide_class!(
    "avx512f,avx512bw,avx512vnni,avx2,f16c",
    tide_abi::CpuClass::X86Vnni,
    VNNI
);
