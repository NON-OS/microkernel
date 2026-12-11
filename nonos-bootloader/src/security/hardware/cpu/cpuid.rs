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

//! The CPUID leaves the CPU security check reads, through the intrinsic,
//! which keeps RBX (those of LLVM) itself: no asm, no unsafe.

#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::{__cpuid, __cpuid_count};

/// Leaf 7 subleaf 0: EBX, ECX, EDX.
#[cfg(target_arch = "x86_64")]
pub fn cpuid_leaf_7() -> (u32, u32, u32) {
    let r = __cpuid_count(7, 0);
    (r.ebx, r.ecx, r.edx)
}

/// Leaf 1: ECX, EDX.
#[cfg(target_arch = "x86_64")]
pub fn cpuid_leaf_1() -> (u32, u32) {
    let r = __cpuid(1);
    (r.ecx, r.edx)
}

/// Leaf 0x8000_0001: EDX.
#[cfg(target_arch = "x86_64")]
pub fn cpuid_extended_leaf() -> u32 {
    __cpuid(0x8000_0001).edx
}
