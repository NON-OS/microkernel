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

//! A family never fills two positions of one path, over many draws.

use super::with_family;
use crate::tests::path_pool::flat;

/*
 * Relays that differ only in family: every pair in a different /16, all
 * flagged for every position. A path through a guard of family 1 takes
 * neither the other family-1 relay as middle nor as exit, over many draws.
 */
#[test]
fn a_family_never_fills_two_positions_of_one_path() {
    use crate::path::through;
    let guard = with_family([10, 1, 0, 1], 1, &[1]);
    let pool = alloc::vec![
        guard.clone(),
        with_family([10, 2, 0, 1], 2, &[1]),
        with_family([10, 3, 0, 1], 3, &[2]),
        with_family([10, 4, 0, 1], 4, &[3]),
        with_family([10, 5, 0, 1], 5, &[]),
    ];
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut roll = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        Some(seed)
    };
    for _ in 0..500 {
        let path = through(&guard, &pool, &flat(), |_| true, &mut roll).expect("a path");
        assert_eq!(path.len(), 3);
        for (i, a) in path.iter().enumerate() {
            for b in &path[i + 1..] {
                assert!(!a.family.shares(&b.family), "two hops of one family");
                assert_ne!(a.address[..2], b.address[..2]);
            }
        }
        assert!(
            path[1..].iter().all(|r| r.address != [10, 2, 0, 1]),
            "the guard's family stays off"
        );
    }
}
