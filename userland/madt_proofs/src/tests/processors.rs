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

//! Which processors the parser records: the usable ones, once each, with
//! the reserved ids and the x2APIC copies of xAPIC processors left out.

use super::build::{lapic, madt, x2apic};
use crate::check;

const ENABLED: u32 = 1;
const ONLINE_CAPABLE: u32 = 2;

fn ids(t: &[u8]) -> alloc::vec::Vec<(u32, bool)> {
    check::madt(t).processors.iter().map(|p| (p.apic_id, p.enabled)).collect()
}

#[test]
fn enabled_processors_are_recorded_once_each() {
    let t = madt(4, 1, &[lapic(0, 0, ENABLED), lapic(1, 2, ENABLED), lapic(2, 2, ENABLED)]);
    assert_eq!(ids(&t), [(0, true), (2, true)]);
}

#[test]
fn an_online_capable_processor_counts_from_revision_five() {
    let entries = [lapic(0, 0, ENABLED), lapic(1, 1, ONLINE_CAPABLE)];
    assert_eq!(ids(&madt(4, 1, &entries)), [(0, true)]);
    assert_eq!(ids(&madt(5, 1, &entries)), [(0, true), (1, false)]);
}

#[test]
fn the_reserved_ids_are_left_out() {
    let t = madt(
        5,
        1,
        &[lapic(0, 0xFF, ENABLED), x2apic(0xFFFF_FFFF, 1, ENABLED), lapic(2, 3, ENABLED)],
    );
    assert_eq!(ids(&t), [(3, true)]);
}

#[test]
fn x2apic_copies_of_xapic_processors_are_left_out() {
    let with_xapic =
        madt(5, 1, &[lapic(0, 0, ENABLED), x2apic(1, 1, ENABLED), x2apic(300, 2, ENABLED)]);
    assert_eq!(ids(&with_xapic), [(0, true), (300, true)]);
    let x2apic_only = madt(5, 1, &[x2apic(1, 1, ENABLED), x2apic(300, 2, ENABLED)]);
    assert_eq!(ids(&x2apic_only), [(1, true), (300, true)]);
}

#[test]
fn a_structure_shorter_than_its_record_is_skipped() {
    let t = madt(5, 1, &[lapic(0, 0, ENABLED), alloc::vec![0, 4, 1, 1]]);
    assert_eq!(ids(&t), [(0, true)]);
}

#[test]
fn an_x2apic_processor_from_id_255_is_kept_beside_xapic_ones() {
    let d = check::madt(&madt(4, 1, &[lapic(0, 0, 1), x2apic(254, 1, 1), x2apic(255, 2, 1)]));
    let ids: alloc::vec::Vec<_> = d.processors.iter().map(|p| p.apic_id).collect();
    assert_eq!(ids, [0, 255]);
}
