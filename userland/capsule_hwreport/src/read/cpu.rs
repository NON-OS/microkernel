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

//! CPUID leaves 0, 1, 7 and 0x80000001, read here: CPUID is unprivileged.
//! Leaf 3 is never read. Another architecture writes no `cpu` line.

use nonos_hwreport::cpu::Cpu;

#[cfg(target_arch = "x86_64")]
pub fn cpu() -> Option<Cpu> {
    use core::arch::x86_64::__cpuid_count as id;
    // SAFETY: CPUID exists on every x86_64 processor and only reads.
    #[allow(unused_unsafe)]
    let (l0, l1, l7, x0) = unsafe { (id(0, 0), id(1, 0), id(7, 0), id(0x8000_0000, 0)) };
    let mut vendor = [0u8; 12];
    vendor[..4].copy_from_slice(&l0.ebx.to_le_bytes());
    vendor[4..8].copy_from_slice(&l0.edx.to_le_bytes());
    vendor[8..].copy_from_slice(&l0.ecx.to_le_bytes());
    let leaf7 = if l0.eax >= 7 { [l7.ebx, l7.ecx, l7.edx] } else { [0; 3] };
    let ext1 = if x0.eax >= 0x8000_0001 {
        #[allow(unused_unsafe)]
        let x1 = unsafe { id(0x8000_0001, 0) };
        [x1.ecx, x1.edx]
    } else {
        [0; 2]
    };
    Some(Cpu { vendor, signature: l1.eax, leaf1: [l1.ecx, l1.edx], leaf7, ext1 })
}

#[cfg(not(target_arch = "x86_64"))]
pub fn cpu() -> Option<Cpu> {
    None
}
