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
//! Activations to Q8_K on the class at hand: `quant::q8_k::quantize`
//! bits on every class, by its own code or by `x86_q8k` on the classes
//! with AVX2.

use super::Kernels;
use crate::quant::q8_k;

/// `q8_k::quantize` of `x` into `d`, `qs` and `bsums`, its bits exactly.
pub fn q8_k(k: &Kernels, x: &[f32], d: &mut [f32], qs: &mut [i8], bsums: &mut [i16]) {
    #[cfg(target_arch = "x86_64")]
    if matches!(
        k.class,
        tide_abi::CpuClass::X86V3
            | tide_abi::CpuClass::X86Avx512
            | tide_abi::CpuClass::X86Vnni
            | tide_abi::CpuClass::X86Amx
    ) {
        // SAFETY: the table of an AVX2 class is handed out only once CPUID shows
        // AVX2, which `x86_q8k::quantize` needs.
        unsafe { super::x86_q8k::quantize(x, d, qs, bsums) };
        return;
    }
    let _ = k;
    q8_k::quantize(x, d, qs, bsums);
}
