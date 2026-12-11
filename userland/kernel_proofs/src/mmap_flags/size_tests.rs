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

//! The length cap of MkMmap: 2560 MiB, whole pages, and a mapping that size
//! fits the per-process window the allocator hands ranges from.

use super::consts::{MAX_MMAP_SIZE, PAGE_SIZE, USER_SPACE_MAX};

const MIB: usize = 1 << 20;

#[test]
fn one_mapping_may_be_2560_mib_and_no_more() {
    assert_eq!(MAX_MMAP_SIZE, 2560 * MIB);
    assert_eq!(MAX_MMAP_SIZE % PAGE_SIZE, 0, "a whole number of pages");
}

#[test]
fn the_largest_mapping_counts_its_pages_without_overflow() {
    let pages = ((MAX_MMAP_SIZE + PAGE_SIZE - 1) / PAGE_SIZE) as u64;
    assert_eq!(pages, 655_360);
    assert!(pages.checked_mul(PAGE_SIZE as u64).is_some_and(|b| b == MAX_MMAP_SIZE as u64));
}

#[test]
fn the_largest_mapping_fits_the_mmap_window_and_user_space() {
    // process/mmap_va/types.rs: USER_MMAP_BASE .. USER_MMAP_END.
    let (base, end) = (0x0000_8000_0000u64, 0x0000_7000_0000_0000u64);
    assert!(end - base > MAX_MMAP_SIZE as u64 * 1024, "room for many");
    assert!(end <= USER_SPACE_MAX);
}
