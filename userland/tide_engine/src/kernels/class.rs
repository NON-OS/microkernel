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
//! Which classes this CPU can run, asked of the CPU itself: no_std has no
//! feature cache, so CPUID and XGETBV are read directly.

use super::Kernels;
use tide_abi::CpuClass;

#[cfg(target_arch = "x86_64")]
mod x86 {
    use core::arch::x86_64::{__cpuid_count, _xgetbv};

    /// (leaf 1 ECX, leaf 7 EBX, leaf 7 ECX)
    fn ids() -> (u32, u32, u32) {
        let one = __cpuid_count(1, 0);
        let seven = __cpuid_count(7, 0);
        (one.ecx, seven.ebx, seven.ecx)
    }

    /// Whether the OS saves the register state a class uses: XMM and YMM
    /// for AVX2, and the opmask and ZMM state too for AVX-512.
    fn os_saves(mask: u64) -> bool {
        let (ecx, _, _) = ids();
        const OSXSAVE: u32 = 1 << 27;
        if ecx & OSXSAVE == 0 {
            return false;
        }
        // SAFETY: OSXSAVE is set, so XGETBV is enabled and reading XCR0 is defined.
        let xcr0 = unsafe { _xgetbv(0) };
        xcr0 & mask == mask
    }

    pub fn avx2() -> bool {
        let (ecx, ebx, _) = ids();
        const FMA: u32 = 1 << 12;
        const F16C: u32 = 1 << 29;
        const AVX2: u32 = 1 << 5;
        ecx & FMA != 0 && ecx & F16C != 0 && ebx & AVX2 != 0 && os_saves(0b110)
    }

    pub fn avx512bw() -> bool {
        let (_, ebx, _) = ids();
        const F: u32 = 1 << 16;
        const BW: u32 = 1 << 30;
        const VL: u32 = 1 << 31;
        avx2() && ebx & (F | BW | VL) == F | BW | VL && os_saves(0b1110_0110)
    }

    pub fn avx512vnni() -> bool {
        let (_, _, ecx) = ids();
        const VNNI: u32 = 1 << 11;
        avx512bw() && ecx & VNNI != 0
    }

    /// The tile unit with its int8 products, its state saved by the OS
    /// (XCR0 bits 17 and 18), and granted to this process: Linux grants
    /// the tile data only on request, so the host must have declared it.
    pub fn amx() -> bool {
        let edx = __cpuid_count(7, 0).edx;
        const TILE: u32 = 1 << 24;
        const INT8: u32 = 1 << 25;
        avx512vnni()
            && edx & (TILE | INT8) == TILE | INT8
            && os_saves(0b11 << 17)
            && super::super::declared::declared(super::CpuClass::X86Amx)
    }
}

/// Whether this CPU can run `class`.
pub fn available(class: CpuClass) -> bool {
    match class {
        CpuClass::Scalar => true,
        #[cfg(target_arch = "x86_64")]
        CpuClass::X86V3 => x86::avx2(),
        #[cfg(target_arch = "x86_64")]
        CpuClass::X86Avx512 => x86::avx512bw(),
        #[cfg(target_arch = "x86_64")]
        CpuClass::X86Vnni => x86::avx512vnni(),
        #[cfg(target_arch = "x86_64")]
        CpuClass::X86Amx => x86::amx(),
        #[cfg(target_arch = "aarch64")]
        CpuClass::ArmNeon | CpuClass::ArmDot | CpuClass::ArmSme => {
            super::class_arm::available(class)
        }
        _ => false,
    }
}

/// Every class this build has kernels for, preferred last. AVX2 comes after
/// the 512-bit classes because it measured faster for one row at a time on
/// every machine measured so far (tide_engine/README.md); the 512-bit ones
/// remain for any session that names them. AMX, where granted, comes last:
/// its rows one at a time are those of AVX2, and its batches are tile products.
/// SME comes before dot until a machine with the unit measures it: its
/// bits are those of dot, and only its speed is unmeasured.
const BUILT: &[CpuClass] = &[
    CpuClass::Scalar,
    CpuClass::X86Avx512,
    CpuClass::X86Vnni,
    CpuClass::X86V3,
    CpuClass::X86Amx,
    CpuClass::ArmSme,
    CpuClass::ArmNeon,
    CpuClass::ArmDot,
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
        _ => None,
    }
}

/// The preferred class this CPU runs.
pub fn best() -> &'static Kernels {
    BUILT.iter().rev().find_map(|c| kernels(*c)).unwrap_or(&super::scalar::SCALAR)
}
