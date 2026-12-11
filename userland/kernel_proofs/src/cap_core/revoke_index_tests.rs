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

//! A revoke over a derivation index that no longer matches the parent
//! fields: the walk notices before it clears anything that is not derived
//! from the revoked slot, the index is rebuilt, and the revoke clears
//! exactly the descendants.

use super::core_rule::{step, Call, Cap, SlotRef, Table};

fn tables(n: usize) -> Vec<Table> {
    (0..n).map(|_| Table::new(u64::MAX, 64)).collect()
}

fn root(t: &mut [Table], pid: usize, h: usize) {
    t[pid].slots[h] = Some(Cap { object: 7, kind: 3, class: 2, rights: 0xF, badge: 0, parent: None, born: 0 });
}

#[test]
fn a_wrong_index_entry_clears_no_stranger_and_the_revoke_still_completes() {
    let mut t = tables(2);
    let mut clock = 1;
    root(&mut t, 0, 1);
    root(&mut t, 1, 9);
    step(&mut t, &mut clock, 0, Call::Copy { src: 1, dst: 2, rights: 0xF }).unwrap();
    step(&mut t, &mut clock, 0, Call::Copy { src: 2, dst: 3, rights: 0x7 }).unwrap();
    super::core_rule::links::rebuild(&mut t);
    // The list of the revoked slot now names a capability not derived from it.
    t[0].links[1].first = Some(SlotRef { pid: 1, handle: 9 });
    step(&mut t, &mut clock, 0, Call::Revoke { slot: 1 }).unwrap();
    assert!(t[1].slots[9].is_some(), "a capability not derived from the slot stays");
    assert!(t[0].slots[1].is_some(), "the revoked slot stays");
    assert_eq!((t[0].slots[2], t[0].slots[3]), (None, None), "every descendant is cleared");
    let mut bad = Vec::new();
    super::index_inv::check(&t, &mut bad);
    assert!(bad.is_empty(), "the index is whole again: {bad:?}");
}
