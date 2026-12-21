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

//! PPTT: a package of two cores sharing an L2 is read with every
//! reference whole, and a parent that loops or names nothing is refused.

use super::build::{cache, node, table};
use crate::check::pptt;

/// At 36 the L2 (28 bytes), at 64 the package (20), at 84 an L1 (28), at
/// 112 core 0 (24), at 136 core 1 (24).
fn package() -> alloc::vec::Vec<alloc::vec::Vec<u8>> {
    alloc::vec![
        cache(0),
        node(1 | 2, 0, &[]),
        cache(36),
        node(2 | 8, 64, &[84]),
        node(2 | 8, 64, &[36])
    ]
}

#[test]
fn a_package_of_two_cores_is_read_whole() {
    let p = pptt(&table(b"PPTT", 2, &package().concat())).unwrap();
    assert_eq!((p.nodes.len(), p.caches.len()), (3, 2));
    assert_eq!(p.caches[1].next_level, Some(36));
}

#[test]
fn a_parent_that_loops_or_names_nothing_is_refused() {
    let mut parts = package();
    parts[1] = node(1 | 2, 112, &[]);
    assert!(pptt(&table(b"PPTT", 2, &parts.concat())).is_none(), "a loop through the package");
    let mut parts = package();
    parts[3] = node(2 | 8, 66, &[84]);
    assert!(pptt(&table(b"PPTT", 2, &parts.concat())).is_none(), "a parent inside a node");
}
