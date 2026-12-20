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

//! Where NONOS keeps its store, plan and data on a believed table: the one
//! partition of each type, the fixed sectors when the table names none, and
//! no place at all when another system sits on the fixed sectors.

use super::build::{disk, Part};
use crate::check;
use crate::hardware::block_device::gpt::places::{NONOS_DATA, NONOS_PLAN, NONOS_STORE};
use crate::hardware::block_device::gpt::{holds, layout, Extent, Layout, Table};

const OTHER: [u8; 16] = *b"another-system!!";

fn laid(parts: &[Part]) -> Layout {
    layout(check::table(&disk(parts, false)).expect("a disk"))
}

#[test]
fn the_table_places_the_store_plan_and_data() {
    let parts = [(NONOS_STORE, 100, 199), (NONOS_PLAN, 200, 209), (NONOS_DATA, 300, 4000)];
    let Layout::At { places, entries, named: true, .. } = laid(&parts) else {
        panic!("not placed")
    };
    assert_eq!(entries.len(), 3);
    assert_eq!(places.store, Extent { first: 100, sectors: 100 });
    assert_eq!(places.plan, Extent { first: 200, sectors: 10 });
    assert_eq!(places.data, Some(Extent { first: 300, sectors: 3701 }));
}

#[test]
fn two_stores_or_a_one_sector_plan_place_nothing_from_the_table() {
    let two = [(NONOS_STORE, 100, 199), (NONOS_STORE, 200, 299), (NONOS_PLAN, 300, 309)];
    assert!(matches!(laid(&two), Layout::At { named: false, .. }));
    let short = [(NONOS_STORE, 100, 199), (NONOS_PLAN, 200, 200)];
    assert!(matches!(laid(&short), Layout::At { named: false, .. }));
}

#[test]
fn another_system_over_the_fixed_sectors_crosses() {
    assert!(matches!(laid(&[(OTHER, 300, 400)]), Layout::Crossed));
}

#[test]
fn the_table_holds_a_partition_by_its_unique_id() {
    let Some(Table::Named(entries, _)) = check::table(&disk(&[(OTHER, 40, 60)], false)) else {
        panic!("no table")
    };
    assert!(holds(&entries, &[1; 16]));
    assert!(!holds(&entries, &[2; 16]));
}
