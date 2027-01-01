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

//! The table holds the maps a compiler and a linker keep for a program of
//! hundreds of packages, and at most MAX_MAPS: one more is ENOMEM, and so
//! is a munmap whose split would make one more, while a munmap that splits
//! nothing may always give maps back.

use super::support::{map, Entry, P};
use crate::linux::abi::errno::ENOMEM;
use crate::linux::file::shared_maps::rules::{admits, unmap, MAX_MAPS};

const MOST: u64 = MAX_MAPS as u64;

/// `n` readers of one file, three pages each, a page apart, in process 1.
fn full(n: u64) -> Vec<Entry> {
    (0..n).map(|i| map(1, 16 + 4 * i, 3, "/f", 0)).collect()
}

#[test]
fn a_linker_keeps_every_package_of_a_server_mapped() {
    let mut all: Vec<Entry> = Vec::new();
    for package in 0..400 {
        let new = map(1, 16 + 4 * package, 3, &format!("/b{package}/_pkg_.a"), 0);
        assert_eq!(admits(&all, &new, false), Ok(()), "package {package}");
        all.push(new);
    }
}

#[test]
fn the_table_stops_at_its_bound() {
    let new = map(2, 16, 1, "/f", 0);
    assert_eq!(admits(&full(MOST - 1), &new, false), Ok(()));
    assert_eq!(admits(&full(MOST), &new, false), Err(ENOMEM));
    assert_eq!(admits(&full(MOST), &map(1, 16, 3, "/f", 0), true), Ok(()), "one replaced");
    assert_eq!(admits(&full(MOST), &map(1, 16, 2, "/f", 0), true), Err(ENOMEM), "one cut");
}

#[test]
fn a_split_past_the_bound_is_refused_and_nothing_else_is() {
    let (hole, all) = ((16 * P + P, P), full(MOST));
    let left = |r: Result<Vec<Entry>, i64>| r.map(|t| t.len());
    assert_eq!(unmap(&all, 1, hole.0, hole.1), Err(ENOMEM), "one more by a split");
    assert_eq!(left(unmap(&full(MOST - 1), 1, hole.0, hole.1)), Ok(MAX_MAPS));
    assert_eq!(left(unmap(&all, 1, 16 * P, 3 * P)), Ok(MAX_MAPS - 1), "one given back");
    assert_eq!(left(unmap(&all, 1, 16 * P, P)), Ok(MAX_MAPS), "one cut short");
    assert_eq!(unmap(&all, 2, hole.0, hole.1), Ok(all.clone()), "another process's");
}
