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
// Written by tools/linux_abi/arm64_table.py from Linux v6.12
// scripts/syscall.tbl (arm64 64-bit ABIs) and arch/x86/entry/syscalls/syscall_64.tbl.
// Do not edit; run the tool.

//! An arm64 call number sent to the part of the table that holds its range.

/// The x86_64 number of arm64 call `nr`, or None.
pub fn to_x86_64(nr: u64) -> Option<u64> {
    match nr {
        0..=91 => super::from_0::to_x86_64(nr),
        92..=181 => super::from_92::to_x86_64(nr),
        182..=287 => super::from_182::to_x86_64(nr),
        288.. => super::from_288::to_x86_64(nr),
    }
}
