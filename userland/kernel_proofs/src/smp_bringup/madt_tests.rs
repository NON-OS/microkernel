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

use super::madt_plan::MadtCpu;
use super::madt_support::{lapic, run, x2};

/* ---- which MADT entries become APs ---- */

#[test]
fn gemini_lake_four_cores_dense_ids() {
    let (aps, c) = run(&[lapic(0), lapic(2), lapic(4), lapic(6)], 0, false, 256);
    assert_eq!(aps, [2, 4, 6]);
    assert_eq!(c.accepted, 3);
}

#[test]
fn hybrid_alder_lake_sparse_ids_and_disabled_slots() {
    // 6P (HT) + 8E: P ids 0..11 in pairs, E ids 0x40..0x47, plus hotplug
    // slots firmware lists disabled.
    let mut e: Vec<MadtCpu> = (0..12).map(lapic).collect();
    e.extend((0x40..0x48).map(lapic));
    e.extend((0x60..0x64).map(|id| MadtCpu { apic_id: id, enabled: false, x2apic_entry: false }));
    let (aps, c) = run(&e, 0, false, 256);
    assert_eq!(aps.len(), 19);
    assert!(aps.contains(&0x47));
    assert_eq!(c.disabled, 4);
}

#[test]
fn bsp_not_first_and_not_zero() {
    let (aps, _) = run(&[lapic(0), lapic(1), lapic(8), lapic(9)], 8, false, 256);
    assert_eq!(aps, [0, 1, 9]);
}

#[test]
fn duplicate_lapic_and_x2apic_entries_start_once() {
    let e = [lapic(0), lapic(2), x2(0), x2(2), x2(4)];
    let (aps, c) = run(&e, 0, true, 256);
    assert_eq!(aps, [2, 4]);
    assert_eq!(c.duplicate, 1);
}

#[test]
fn no_processor_list_starts_no_ap() {
    // With no MADT the kernel guesses no APIC id: it plans from no entries,
    // and this CPU runs alone.
    let (aps, c) = run(&[], 0, false, 256);
    assert!(aps.is_empty());
    assert_eq!(c, Default::default());
    assert_eq!(super::probe_words::ONE_CPU, b"[SMP] one CPU: firmware lists no others");
}

#[test]
fn cpus_left_offline_are_said_in_plain_words() {
    use super::probe_words::{PAST_LIMIT, UNREACHABLE};
    assert!(PAST_LIMIT.starts_with("CPUs left offline: ") && PAST_LIMIT.ends_with("at most"));
    assert!(UNREACHABLE.starts_with("CPUs left offline: ") && UNREACHABLE.contains("(xAPIC)"));
    for w in [PAST_LIMIT, UNREACHABLE] {
        assert!(!w.contains("MAX_CPUS") && !w.contains("0xFE") && !w.contains("APIC id"), "{w}");
    }
}

/// With no MADT the boot processor runs alone: no secondary is started on an
/// APIC id the firmware did not name, whatever CPUID counts
/// (probe_x86_64/mod.rs, `secondaries`, which reaches the APIC and the
/// tables and so is held by its text).
#[test]
fn with_no_madt_no_secondary_is_started_on_a_guessed_id() {
    const PROBE: &str = include_str!("../../../../src/smp/topology/detection/probe_x86_64/mod.rs");
    let body = &PROBE[PROBE.find("fn secondaries(").expect("secondaries")..];
    let none = body.find("if processors.is_empty() {").expect("the no-MADT branch");
    let branch = &body[none..none + body[none..].find("\n    }").expect("its end")];
    assert!(branch.trim_end().ends_with("return Vec::new();"), "{branch}");
    assert!(
        !branch.contains("cpuid_cpus.min") && !branch.contains(".."),
        "no ids guessed: {branch}"
    );
}
