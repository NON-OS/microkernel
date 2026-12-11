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
//! Which classes this CPU can run (`class_x86`, `class_arm`), their
//! tables, and the one preferred.

use super::Kernels;
use tide_abi::CpuClass;

#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[path = "wasm128.rs"]
mod wasm128;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
#[path = "wasm128_sums.rs"]
mod wasm128_sums;

/// Whether this CPU can run `class`.
pub fn available(class: CpuClass) -> bool {
    match class {
        CpuClass::Scalar => true,
        #[cfg(target_arch = "x86_64")]
        CpuClass::X86V3 => super::class_x86::avx2(),
        #[cfg(target_arch = "x86_64")]
        CpuClass::X86Avx512 => super::class_x86::avx512bw(),
        #[cfg(target_arch = "x86_64")]
        CpuClass::X86Vnni => super::class_x86::avx512vnni(),
        #[cfg(target_arch = "x86_64")]
        CpuClass::X86Amx => super::class_x86::amx(),
        #[cfg(target_arch = "aarch64")]
        CpuClass::ArmNeon | CpuClass::ArmDot | CpuClass::ArmSme => {
            super::class_arm::available(class)
        }
        #[cfg(target_arch = "wasm32")]
        CpuClass::Wasm128 => cfg!(target_feature = "simd128"),
        _ => false,
    }
}

/// Every class this build has kernels for, preferred last: on x86-64 the
/// widest the CPU and its OS run, VNNI, then AVX-512, then AVX2. The 512-bit
/// classes' row kernels are at or above AVX2 on every format
/// (tide-kernels, B10), and their batches are those of AVX2. AMX, where granted,
/// comes last: its rows one at a time are VNNI and those of AVX-512, and its
/// batches are tile products. SME comes before dot until a machine with the
/// unit measures it: its bits are those of dot, and only its speed is unmeasured.
const BUILT: &[CpuClass] = &[
    CpuClass::Scalar,
    CpuClass::X86V3,
    CpuClass::X86Avx512,
    CpuClass::X86Vnni,
    CpuClass::X86Amx,
    CpuClass::ArmSme,
    CpuClass::ArmNeon,
    CpuClass::ArmDot,
    CpuClass::Wasm128,
];

/// The kernels of `class`, or None when this CPU or build cannot run it.
pub fn kernels(class: CpuClass) -> Option<&'static Kernels> {
    if !available(class) {
        return None;
    }
    match class {
        CpuClass::Scalar => Some(&super::scalar::SCALAR),
        #[cfg(target_arch = "x86_64")]
        CpuClass::X86V3 => Some(&super::x86_avx2::AVX2),
        #[cfg(target_arch = "x86_64")]
        CpuClass::X86Avx512 => Some(&super::x86_avx512::AVX512),
        #[cfg(target_arch = "x86_64")]
        CpuClass::X86Vnni => Some(&super::x86_vnni::VNNI),
        #[cfg(target_arch = "x86_64")]
        CpuClass::X86Amx => Some(&super::x86_amx::AMX),
        #[cfg(target_arch = "aarch64")]
        CpuClass::ArmNeon => Some(&super::arm_neon::NEON),
        #[cfg(target_arch = "aarch64")]
        CpuClass::ArmDot => Some(&super::arm_dot::DOT),
        #[cfg(target_arch = "aarch64")]
        CpuClass::ArmSme => Some(&super::arm_sme_table::SME),
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        CpuClass::Wasm128 => Some(&wasm128::WASM128),
        _ => None,
    }
}

/// The preferred class this CPU runs.
pub fn best() -> &'static Kernels {
    BUILT.iter().rev().find_map(|c| kernels(*c)).unwrap_or(&super::scalar::SCALAR)
}
