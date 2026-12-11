// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

// Through the intrinsic, which keeps RBX (those of LLVM) itself: no asm, no unsafe.

/// Leaf 0x8000_001F (AMD memory encryption): EAX, EBX.
#[cfg(target_arch = "x86_64")]
pub fn cpuid_mem_encrypt() -> (u32, u32) {
    let r = core::arch::x86_64::__cpuid(0x8000_001F);
    (r.eax, r.ebx)
}

/// Leaf 0x8000_0008: EAX, the physical and linear address widths.
#[cfg(target_arch = "x86_64")]
pub fn cpuid_addr_sizes() -> u32 {
    core::arch::x86_64::__cpuid(0x8000_0008).eax
}

/// Leaf 7 subleaf 0, ECX bit 13: total memory encryption.
#[cfg(target_arch = "x86_64")]
pub fn check_tme() -> bool {
    (core::arch::x86_64::__cpuid_count(7, 0).ecx & (1 << 13)) != 0
}
