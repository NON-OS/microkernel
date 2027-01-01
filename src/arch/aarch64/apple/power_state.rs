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

//! The register of a power domain of an Apple machine, as Linux
//! drivers/pmdomain/apple/pmgr-pwrstate.c (AsahiLinux/linux at 8488d50) and
//! m1n1 src/pmgr.c (at e7183b6) give it: bits 3:0 the state asked for, 7:4
//! the state it is in, 0xf on.

const ON: u32 = 0xf;
const ACTUAL_SHIFT: u32 = 4;
/// The hardware gates the domain by itself while the state asked for is on,
/// and wakes it on use.
const AUTO_ENABLE: u32 = 1 << 28;

/// Whether a device behind the domain can be reached.
pub fn is_on(value: u32) -> bool {
    value >> ACTUAL_SHIFT & 0xf == ON || (value & 0xf == ON && value & AUTO_ENABLE != 0)
}
