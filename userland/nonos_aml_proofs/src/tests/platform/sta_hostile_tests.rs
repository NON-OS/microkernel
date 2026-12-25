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

//! _STA that never ends, faults, sleeps past the budget, or answers what is
//! no status: each device so marked is taken as absent, its _INI and its
//! children's left unrun and the fault reported, and every other device is
//! found and initialised as if it were not there. Nothing hangs: each _STA
//! stops at the budget of one evaluation.

use std::time::Instant;

use super::run::evaluator;
use crate::consts::at;
use crate::enc::*;
use crate::exec::FaultKind;
use crate::platform::{initialize, inventory};
use crate::probe::Probe;
use crate::run::{boot, num};

/// An _INI that adds `k` to \SUM.
fn ini(k: u64) -> Vec<u8> {
    method("_INI", 0, &e(0x72, &[&name("\\SUM"), &int(k), &name("\\SUM")]))
}

fn forever() -> Vec<u8> {
    pkg(0xA2, &cat(&[&int(1), &[0xA3]]))
}

/// Sleep 1000 ms, for ever.
fn sleeps() -> Vec<u8> {
    pkg(0xA2, &cat(&[&int(1), &e(0x5B22, &[&int(1000)])]))
}

/// The hostile _STA bodies, each with what it is.
fn hostile() -> Vec<(&'static str, Vec<u8>)> {
    let divide = e(0xA4, &[&e(0x78, &[&int(1), &int(0), &[0], &[0]])]);
    vec![
        ("loops", method("_STA", 0, &forever())),
        ("sleeps", method("_STA", 0, &sleeps())),
        ("divides by zero", method("_STA", 0, &divide)),
        ("reads what is not there", method("_STA", 0, &ret(&e(0x83, &[&name("\\NONE")])))),
        ("returns a string", method("_STA", 0, &ret(&string("ON")))),
        ("returns a buffer", method("_STA", 0, &ret(&buffer(4, &[0xF, 0, 0, 0])))),
        ("returns a package", method("_STA", 0, &ret(&package(1, &[int(0xF)])))),
        ("is a string", name_obj("_STA", &string("0x0F"))),
        ("asks for an argument", method("_STA", 1, &ret(&arg(0)))),
    ]
}

/// A good device first and last, the hostile one between, each with an
/// _INI and a child with one.
fn table(bad: &[u8]) -> Vec<u8> {
    let kid = |k| device("KID", &ini(k));
    cat(&[
        &name_obj("\\SUM", &int(0)),
        &device("\\_SB.GOOD", &cat(&[&ini(1), &kid(2)])),
        &device("\\_SB.BAD", &cat(&[bad, &ini(0x100), &kid(0x200)])),
        &device("\\_SB.LAST", &cat(&[&name_obj("_STA", &int(0xF)), &ini(4)])),
    ])
}

#[test]
fn each_hostile_sta_marks_its_device_off_and_leaves_the_rest() {
    for (what, bad) in hostile() {
        let (mut aml, _) = boot(&table(&bad), 2);
        let mut probe = Probe::default();
        let started = Instant::now();
        let r = initialize(&mut aml, &mut evaluator(&mut probe));
        let took = started.elapsed();
        let bad_id = at(&aml, "\\_SB.BAD").unwrap();
        assert_eq!(r.absent, [bad_id], "{what}: marked off");
        assert_eq!(r.sta_failed.len(), 1, "{what}: reported once");
        assert_eq!(r.sta_failed[0].0, bad_id, "{what}");
        assert_eq!(r.ran.len(), 3, "{what}: GOOD, its KID and LAST");
        assert!(r.ran.iter().all(|(_, x)| x.is_ok()), "{what}");
        let sum = at(&aml, "\\SUM").unwrap();
        let got = num(&evaluator(&mut probe)(&mut aml, sum, vec![]).unwrap());
        assert_eq!(got, 1 + 2 + 4, "{what}: nothing of BAD's ran");
        assert!(took.as_secs() < 60, "{what}: ended, in {took:?}");
    }
}

#[test]
fn the_inventory_lists_a_hostile_device_with_no_status() {
    for (what, bad) in hostile() {
        let (mut aml, _) = boot(&table(&bad), 2);
        let mut probe = Probe::default();
        let (devs, failed) = inventory(&mut aml, &mut evaluator(&mut probe));
        let bad_id = at(&aml, "\\_SB.BAD").unwrap();
        let of = |id| devs.iter().find(|d| d.id == id).map(|d| d.sta);
        assert_eq!(of(bad_id), Some(0), "{what}: listed, neither present nor working");
        assert_eq!(of(at(&aml, "\\_SB.GOOD").unwrap()), Some(0xF), "{what}");
        assert_eq!(of(at(&aml, "\\_SB.LAST").unwrap()), Some(0xF), "{what}");
        assert!(failed.iter().any(|(id, _)| *id == bad_id), "{what}: its fault kept");
    }
}

#[test]
fn a_loop_stops_at_the_step_budget_and_a_sleep_at_the_time_budget() {
    let kinds = [("loops", FaultKind::Steps), ("sleeps", FaultKind::Time)];
    for (what, kind) in kinds {
        let bad = hostile().into_iter().find(|(w, _)| *w == what).unwrap().1;
        let (mut aml, _) = boot(&table(&bad), 2);
        let r = initialize(&mut aml, &mut evaluator(&mut Probe::default()));
        assert_eq!(r.sta_failed[0].1.kind, kind, "{what}");
    }
}

/// Bits no device has: present cleared under the others is absent, every
/// bit set is present and working, and bits past the five defined change
/// nothing the walk reads.
#[test]
fn a_status_with_odd_bits_is_read_by_present_and_functioning_alone() {
    for (sta, below, ini_runs) in [
        (0x2, false, false),
        (0x8, true, false),
        (u64::MAX, true, true),
        (0xFFFF_FFF0, false, false),
    ] {
        let bad = name_obj("_STA", &int(sta));
        let (mut aml, _) = boot(&table(&bad), 2);
        let mut probe = Probe::default();
        let r = initialize(&mut aml, &mut evaluator(&mut probe));
        let bad_id = at(&aml, "\\_SB.BAD").unwrap();
        assert!(r.sta_failed.is_empty(), "{sta:#x}: an integer is a status");
        assert_eq!(r.absent.contains(&bad_id), !below, "{sta:#x}");
        let sum = at(&aml, "\\SUM").unwrap();
        let got = num(&evaluator(&mut probe)(&mut aml, sum, vec![]).unwrap());
        let own = if ini_runs { 0x100 } else { 0 };
        let kid = if below { 0x200 } else { 0 };
        assert_eq!(got, 1 + 2 + 4 + own + kid, "{sta:#x}");
    }
}
