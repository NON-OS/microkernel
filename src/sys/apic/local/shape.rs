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

//! Which offsets the local APIC accessors take, apart from the accessors so
//! a host test can run it.

/// Whether `reg` has the shape of a local APIC register: a multiple of 16
/// up to 0x3F0. The x2APIC MSR for one is 0x800 + reg / 16, so any other
/// offset would name an MSR outside the range of the APIC, and in xAPIC mode a
/// dword that is no register or past the page.
pub(crate) const fn shaped(reg: u32) -> bool {
    reg <= 0x3F0 && reg.is_multiple_of(16)
}
