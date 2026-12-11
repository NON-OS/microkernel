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

//! `cpuid_max_leaf` and `cpuid_max_extended_leaf`: the highest standard and
//! extended CPUID leaves, from leaves 0 and 0x80000000.

use super::cpuid_core::cpuid;

#[inline]
pub fn cpuid_max_leaf() -> u32 {
    let (eax, _, _, _) = cpuid(0);
    eax
}

#[inline]
pub fn cpuid_max_extended_leaf() -> u32 {
    let (eax, _, _, _) = cpuid(0x80000000);
    eax
}
