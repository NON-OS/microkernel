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
 * Which store writes MkStoreWrite flushes the disk around: those that put
 * down any sector of the table at the front of the store, mounted by path.
 */

#[cfg(test)]
#[path = "../../../../src/syscall/microkernel/store_order.rs"]
mod order;

#[cfg(test)]
mod tests {
    use super::order::{in_table, TABLE_SECTORS};

    const BASE: u64 = 256;

    #[test]
    fn the_table_is_the_header_and_every_descriptor_in_whole_sectors() {
        assert_eq!(TABLE_SECTORS, 129);
    }

    #[test]
    fn a_write_of_the_first_or_last_table_sector_is_in_the_table() {
        assert!(in_table(BASE, 1));
        assert!(in_table(BASE + TABLE_SECTORS - 1, 1));
        assert!(in_table(BASE + 1, 16));
    }

    #[test]
    fn a_payload_past_the_table_is_not() {
        assert!(!in_table(BASE + TABLE_SECTORS, 1));
        assert!(!in_table(BASE + TABLE_SECTORS, 16));
        assert!(!in_table(BASE - 16, 16));
    }

    #[test]
    fn a_write_that_runs_into_the_table_from_either_side_is_in_it() {
        assert!(in_table(BASE - 1, 2));
        assert!(in_table(BASE + TABLE_SECTORS - 1, 16));
    }

    #[test]
    fn no_sectors_and_a_wrapping_extent_are_judged_without_overflow() {
        assert!(!in_table(BASE, 0));
        assert!(!in_table(u64::MAX, 16));
        assert!(!in_table(u64::MAX - 1, u64::MAX));
    }
}
