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

/*
 * The walk down to the last-level page table that the install of the kernel and
 * remove walkers share: a block on the way stops it before its frame is
 * read as a table. The file of the kernel, over the x86_64 descriptor.
 */

#[path = "../../../../src/memory/paging/manager/mapping/descend.rs"]
mod descend;
#[cfg(test)]
mod tests;
