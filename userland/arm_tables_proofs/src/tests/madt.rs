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

//! The GIC MADT: GICCs are kept in order, other types are passed over by
//! their length, and a GICC shorter than its type refuses the table.

use super::build::{gicc, madt as table, structure};
use crate::check::madt;

#[test]
fn giccs_are_kept_in_order_past_other_types() {
    let g = madt(&table(&[gicc(0), structure(0x7F, &[0; 6]), gicc(1)])).unwrap();
    let uids: alloc::vec::Vec<_> = g.gicc.iter().map(|c| c.uid).collect();
    assert_eq!(uids, [0, 1]);
}

#[test]
fn a_gicc_shorter_than_its_type_refuses_the_table() {
    assert!(madt(&table(&[structure(0x0B, &[0; 60])])).is_none());
}

#[test]
fn each_gic_part_is_kept_by_its_type() {
    let gicd = structure(0x0C, &[0; 22]);
    let gicr = structure(0x0E, &[0; 14]);
    let its = structure(0x0F, &[0; 18]);
    let g = madt(&table(&[gicd, gicc(0), gicr, its])).unwrap();
    let kept = [g.gicc.len(), g.gicd.len(), g.gicr.len(), g.its.len()];
    assert_eq!(kept, [1, 1, 1, 1]);
}
