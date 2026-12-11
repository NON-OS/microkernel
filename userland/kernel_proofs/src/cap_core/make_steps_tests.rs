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
//! make two pure steps (core/make.rs): pick charges one index or refuses
//! with nothing taken, and root puts the full rights of the kind in the slot.

use super::core_rule::make::{pick, rights_of, root, MakeError};
use super::core_rule::objects::Objects;
use super::core_rule::quota::Quota;
use super::core_rule::{Table, KIND_ENDPOINT, KIND_NOTIFICATION};

#[test]
fn pick_charges_one_index_and_refuses_at_the_limit() {
    let (mut objs, mut quota) = (Objects::new(0), Quota::new());
    let id = pick(&mut objs, &mut quota, 1, KIND_ENDPOINT, 1).expect("room for one");
    assert_eq!(quota.count[1], 1);
    let before = objs.used.iter().filter(|u| **u).count();
    assert_eq!(pick(&mut objs, &mut quota, 1, KIND_ENDPOINT, 1), Err(MakeError::Quota));
    assert_eq!(objs.used.iter().filter(|u| **u).count(), before, "nothing taken");
    assert_eq!(quota.count[1], 1);
    assert_ne!(pick(&mut objs, &mut quota, 2, KIND_NOTIFICATION, 1), Ok(id), "another index");
}

#[test]
fn root_puts_the_kinds_rights_in_the_slot_and_refuses_another_kind() {
    let mut tables: Vec<Table> = (0..2).map(|_| Table::new(u64::MAX, 8)).collect();
    let mut clock = 1;
    root(&mut tables, &mut clock, 1, 2, 5, KIND_ENDPOINT).expect("made");
    let k = tables[1].slots[2].expect("the root");
    assert_eq!((k.object, k.rights, k.parent), (5, rights_of(KIND_ENDPOINT).unwrap(), None));
    assert_eq!(clock, 2);
    assert_eq!(root(&mut tables, &mut clock, 1, 3, 6, 0xEE), Err(MakeError::NotMade));
    assert!(tables[1].slots[3].is_none());
    assert_eq!(rights_of(0xEE), None);
}
