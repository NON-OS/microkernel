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

//! CPACR_EL1.ZEN: SVE for the kernel, not for EL0. No HWCAP word names SVE to
//! a process and the switch carries the 128 bits of a Q register, so an SVE
//! instruction at EL0 traps. In streaming mode SMEN decides instead.

const ZEN: u64 = 0b11 << 16;
const ZEN_EL1_ONLY: u64 = 0b01 << 16;

/// `cpacr` with ZEN written whole, since a reset leaves the field UNKNOWN.
pub const fn sve_for_el1_only(cpacr: u64) -> u64 {
    cpacr & !ZEN | ZEN_EL1_ONLY
}
