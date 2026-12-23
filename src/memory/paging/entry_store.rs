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

//! `store`: the one write into an x86_64 page-table entry. Every table
//! word the kernel sets, in a live table or a fresh one, is set here, so a
//! build that keeps table frames read-only opens its window in one place.

/// Set the table entry `slot` to `value`.
#[inline]
pub fn store(slot: &mut u64, value: u64) {
    #[cfg(not(feature = "nonos-ro-page-tables"))]
    {
        *slot = value;
    }
    #[cfg(feature = "nonos-ro-page-tables")]
    super::table_window::write(slot, value);
}

/// Set every entry of `table` to zero: a fresh table before it is linked,
/// or one no table names any more before it is given back.
pub fn clear(table: &mut [u64; 512]) {
    #[cfg(not(feature = "nonos-ro-page-tables"))]
    for slot in table.iter_mut() {
        *slot = 0;
    }
    #[cfg(feature = "nonos-ro-page-tables")]
    super::table_window::write_all(table, 0);
}
