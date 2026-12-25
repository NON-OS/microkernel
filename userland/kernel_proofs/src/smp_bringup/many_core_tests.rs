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

//! Eight cores, one of them turned off in the MADT or missing from it: the
//! other seven run, the one turned off is named by its APIC id, and a table
//! naming fewer than the chip counts says so with both numbers, only when
//! the count is one the chip gives for its package (leaf 0B). The boot CPU
//! is never started again, and nothing is guessed for the one missing.

use super::madt_plan::MadtCpu;
use super::madt_support::{lapic, run, x2};
use super::named::{fewer_named, turned_off};
use super::probe_words::{NAMED_FEWER, TURNED_OFF};

fn off(id: u32) -> MadtCpu {
    MadtCpu { apic_id: id, enabled: false, x2apic_entry: false }
}

/// Eight cores, APIC ids 0..8, the boot CPU 0; core `k` as `entry` gives it,
/// or left out when None.
fn eight(k: u32, entry: Option<fn(u32) -> MadtCpu>) -> Vec<MadtCpu> {
    (0..8).filter_map(|id| if id == k { entry.map(|e| e(id)) } else { Some(lapic(id)) }).collect()
}

#[test]
fn one_core_turned_off_is_named_and_the_other_six_aps_start() {
    for k in 1..8 {
        let table = eight(k, Some(off));
        let (aps, c) = run(&table, 0, false, 64);
        let want: Vec<u32> = (1..8).filter(|&id| id != k).collect();
        assert_eq!(aps, want, "core {k} off: the rest started, in MADT order");
        assert_eq!(c.disabled, 1, "core {k}");
        assert_eq!(turned_off(&table).collect::<Vec<_>>(), [k], "named by its APIC id");
        assert_eq!(fewer_named(8, &table, 0), None, "listed, so not missing");
    }
}

#[test]
fn one_core_missing_from_the_table_is_counted_and_the_named_ones_start() {
    for k in 1..8 {
        let table = eight(k, None);
        let (aps, c) = run(&table, 0, false, 64);
        assert_eq!(aps.len(), 6, "core {k} missing: the six others named start");
        assert!(!aps.contains(&k), "core {k}: no id guessed for it");
        assert_eq!(c.disabled, 0);
        assert_eq!(turned_off(&table).count(), 0, "nothing named off");
        assert_eq!(fewer_named(8, &table, 0), Some((8, 7)), "core {k}: both numbers");
    }
}

#[test]
fn the_boot_core_missing_from_its_own_table_still_counts_once() {
    let table: Vec<MadtCpu> = (1..8).map(lapic).collect();
    let (aps, _) = run(&table, 0, false, 64);
    assert_eq!(aps, [1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(fewer_named(8, &table, 0), None, "the boot CPU runs, so eight are known");
}

#[test]
fn a_core_listed_twice_or_by_both_entry_kinds_is_one_core() {
    let mut table = eight(9, None);
    table.push(x2(3));
    table.push(off(5));
    table.push(off(5));
    assert_eq!(fewer_named(8, &table, 0), None, "the same eight ids");
    assert_eq!(turned_off(&table).collect::<Vec<_>>(), [5], "named once");
    let reserved = [lapic(0xFF), MadtCpu { apic_id: u32::MAX, enabled: true, x2apic_entry: true }];
    let mut with: Vec<MadtCpu> = (0..7).map(lapic).collect();
    with.extend(reserved);
    assert_eq!(fewer_named(8, &with, 0), Some((8, 7)), "a reserved id names no core");
}

#[test]
fn a_chip_counting_fewer_than_the_table_names_says_nothing() {
    let table = eight(9, None);
    assert_eq!(fewer_named(4, &table, 0), None, "another package's cores");
    assert_eq!(fewer_named(8, &table, 0), None);
}

/// The words, and the boot saying them on the planner's answer, the fewer
/// line only for a count from leaf 0B.
#[test]
fn the_boot_names_each_core_off_and_a_short_table_in_plain_words() {
    assert!(TURNED_OFF.starts_with("is turned off in the firmware's table (MADT)"));
    assert!(TURNED_OFF.ends_with("it is not started, and the others run"));
    assert!(NAMED_FEWER.contains("names fewer processors than the chip counts"));
    assert!(NAMED_FEWER.ends_with("only those it names are started"));
    const PROBE: &str = include_str!("../../../../src/smp/topology/detection/probe_x86_64/mod.rs");
    let body = &PROBE[PROBE.find("fn secondaries(").expect("secondaries")..];
    assert!(body.contains("for id in named::turned_off(&entries) {"));
    assert!(body.contains("words::TURNED_OFF"));
    assert!(body.contains("named::fewer_named(cpuid_cpus, &entries, own).filter(|_| counted)"));
    assert!(PROBE.contains("secondaries(topology.logical_cpus, max_basic >= 0x0B)"));
}
