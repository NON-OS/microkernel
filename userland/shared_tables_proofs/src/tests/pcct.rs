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

//! PCCT subspaces: they tile the table from offset 48, each keeps its place
//! and its type, and a table they do not tile is not read.

use alloc::vec::Vec;

use super::build::{pcct as table, subspace};
use crate::check::pcct;

#[test]
fn subspaces_of_every_type_keep_their_place() {
    let lens = [62, 62, 90, 164, 164, 96, 2];
    let kinds = [0, 1, 2, 3, 4, 5, 9];
    let subs: Vec<_> = kinds.iter().zip(lens).map(|(k, n)| subspace(*k, n)).collect();
    let p = pcct(&table(1, &subs)).expect("a table they tile is read");
    assert!(p.interrupt_completion);
    let read: Vec<_> = p.subspaces.iter().map(|s| s.map(|s| s.kind)).collect();
    assert_eq!(read, [Some(0), Some(1), Some(2), Some(3), Some(4), Some(5), None]);
}

#[test]
fn a_subspace_shorter_than_its_type_keeps_its_place_unread() {
    let p = pcct(&table(0, &[subspace(2, 62), subspace(0, 62)])).unwrap();
    assert_eq!(p.subspaces.len(), 2);
    assert!(p.subspaces[0].is_none() && p.subspaces[1].is_some());
}

#[test]
fn a_table_its_subspaces_do_not_tile_is_not_read() {
    let mut s = subspace(0, 62);
    s[1] = 63;
    assert!(pcct(&table(0, &[s])).is_none(), "a subspace past the table");
    assert!(pcct(&table(0, &[subspace(0, 62), vec![0, 1]])).is_none(), "a length below 2");
}

#[test]
fn no_more_subspaces_are_read_than_there_are_identifiers() {
    let subs: Vec<_> = (0..300).map(|_| subspace(9, 2)).collect();
    assert_eq!(pcct(&table(0, &subs)).unwrap().subspaces.len(), 256);
}

#[test]
fn each_subspace_window_comes_from_the_offsets_of_its_type() {
    let mut subs = alloc::vec![subspace(0, 62), subspace(3, 164), subspace(5, 96)];
    for s in &mut subs {
        (2..s.len()).for_each(|i| s[i] = i as u8);
    }
    let p = pcct(&table(0, &subs)).unwrap();
    let windows: Vec<_> = p.subspaces.iter().flatten().map(|s| (s.base, s.length)).collect();
    let le = |b: core::ops::Range<u8>| b.rev().fold(0u64, |v, x| v << 8 | u64::from(x));
    assert_eq!(
        windows,
        [(le(8..16), le(16..24)), (le(8..16), le(16..20)), (le(4..12), le(12..20))]
    );
}
