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

//! The shelf of kept pages stays within its budget: the files least recently
//! used go first, and a file past the budget alone, as libLLVM is beside a
//! budget of 96 MiB, keeps only its last pages instead of every one it read.

use super::page_shelf_trim::{trim, Kept, Pages};

const PAGE: usize = 4096;

fn file(tag: u8, pages: std::ops::Range<usize>) -> Kept {
    let kept: Pages = pages.map(|i| (i, vec![tag; PAGE])).collect();
    let n = kept.len() * PAGE;
    ([tag; 16], kept, n)
}

#[test]
fn the_least_recently_used_files_go_first() {
    let mut shelf = vec![file(1, 0..4), file(2, 0..4), file(3, 0..4)];
    trim(&mut shelf, 8 * PAGE, PAGE);
    assert_eq!(shelf.iter().map(|e| e.0[0]).collect::<Vec<_>>(), vec![2, 3]);
    assert!(shelf.iter().all(|e| e.1.len() == 4));
}

#[test]
fn a_file_past_the_budget_alone_keeps_only_its_last_pages() {
    let mut shelf = vec![file(1, 0..2), file(9, 0..40)];
    trim(&mut shelf, 8 * PAGE, PAGE);
    assert_eq!(shelf.len(), 1);
    let (digest, kept, counted) = &shelf[0];
    assert_eq!(digest[0], 9);
    assert_eq!(kept.keys().copied().collect::<Vec<_>>(), (32..40).collect::<Vec<_>>());
    assert_eq!(*counted, 8 * PAGE);
}

#[test]
fn a_shelf_within_its_budget_is_left_as_it_is() {
    let mut shelf = vec![file(1, 0..3), file(2, 5..10)];
    trim(&mut shelf, 8 * PAGE, PAGE);
    assert_eq!(shelf.len(), 2);
    assert_eq!(shelf.iter().map(|e| e.1.len()).collect::<Vec<_>>(), vec![3, 5]);
    trim(&mut Vec::new(), 0, PAGE);
}
