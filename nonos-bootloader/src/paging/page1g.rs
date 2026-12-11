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

// CPUID.80000001H:EDX[26] (PDPE1GB) reports 1 GiB page support. It is
// an optional feature: present on QEMU default CPU and essentially
// all bare metal from the last decade, but absent on some hypervisor
// CPU profiles, notably the default of VirtualBox. Where it is absent,
// setting the PS bit in a PDPTE is a reserved-bit page fault, so the
// identity and directmap builders consult this to choose 1 GiB leaves
// where allowed and 2 MiB leaves where not.
pub fn supports_1gib_pages() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        // Leaf 0x8000_0001 exists on every CPU that runs long mode (it is
        // where long mode is reported); the intrinsic keeps RBX, as the
        // asm push/pop it replaces did while claiming `nostack`.
        let r = core::arch::x86_64::__cpuid(0x8000_0001);
        (r.edx & (1 << 26)) != 0
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}
