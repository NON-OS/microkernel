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

#[cfg(target_arch = "x86_64")]
pub fn cpu_rng_supported() -> bool {
    let rdrand = (core::arch::x86_64::__cpuid(1).ecx & (1 << 30)) != 0;
    // Leaf 7 is read at subleaf 0, as the bit of RDSEED is defined there.
    let rdseed = (core::arch::x86_64::__cpuid_count(7, 0).ebx & (1 << 18)) != 0;
    rdrand || rdseed
}
