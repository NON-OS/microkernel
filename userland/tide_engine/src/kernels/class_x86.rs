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
//! What an x86-64 CPU has, asked of it: no_std has no feature cache, so
//! CPUID and XGETBV are read directly. AMX alone is also the OS to grant,
//! so the host declares it (`declared`).

use super::declared::declared;
use core::arch::x86_64::{__cpuid_count, _xgetbv};
use tide_abi::CpuClass;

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
        && declared(CpuClass::X86Amx)
}
