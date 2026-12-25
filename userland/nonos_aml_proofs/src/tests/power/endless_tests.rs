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

//! A battery's _BST, _BIX and _BIF, an adapter's _PSR and a zone's _TMP
//! made to loop for ever, sleep for ever, fault or answer a string, read
//! as capsule_acpi reads them (its power/read.rs mounted, each method
//! under the budget its name gives, as boot/eval.rs picks it). Each stops
//! at the status budget, a tenth of a million steps or a second and a half
//! of sleep; what it was to give reads as unknown, never a wrong value, and
//! the kernel's word says so; a _BIX that will not end leaves _BIF to give
//! the battery's information; once firmware answers again, every reading
//! comes back.

use super::read::{find, read_adapter, read_info, read_status};
use super::state::Power;
use super::word::{word, AC_KNOWN, MINUTES_KNOWN, UNKNOWN_PERCENT};
use crate::consts::at;
use crate::enc::*;
use crate::exec::{ExecLimits, Fault, FaultKind, Machine};
use crate::load::Aml;
use crate::namespace::Id;
use crate::object::Object;
use crate::platform::inventory;
use crate::rig::Rig;
use crate::thermal::temperature;

const LOOPS: u64 = 1;
const SLEEPS: u64 = 2;
const FAULTS: u64 = 3;
const GARBAGE: u64 = 4;
const MODES: [&str; 5] = ["\\MBST", "\\MBIX", "\\MBIF", "\\MPSR", "\\MTMP"];

/// What `mode` names makes the method do before its own answer.
fn hostile(mode: &str) -> Vec<u8> {
    let is = |k: u64| e(0x93, &[&name(mode), &int(k)]);
    let forever = pkg(0xA2, &cat(&[&int(1), &[0xA3]]));
    let sleeps = pkg(0xA2, &cat(&[&int(1), &e(0x5B22, &[&int(1000)])]));
    let divide = e(0x78, &[&int(1), &name("\\ZRO"), &[0], &[0]]);
    cat(&[
        &if_(&is(LOOPS), &forever),
        &if_(&is(SLEEPS), &sleeps),
        &if_(&is(FAULTS), &divide),
        &if_(&is(GARBAGE), &ret(&string("garbage"))),
    ])
}

fn ints(v: &[u64]) -> Vec<Vec<u8>> {
    v.iter().map(|v| int(*v)).collect()
}

fn texts() -> Vec<Vec<u8>> {
    ["BAT-57", "0001", "LION", "NONOS"].map(string).to_vec()
}

/// 1500 mA drawn from 2565 mAh of 4500: 57%, an hour and 42 minutes left.
fn src() -> Vec<u8> {
    let bst = package(4, &ints(&[1, 1500, 2565, 11800]));
    let mut bix = ints(&[0, 1, 5000, 4500, 1, 11800, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0]);
    bix.extend(texts());
    let mut bif = ints(&[1, 5000, 4500, 1, 11800, 0, 0, 0, 0]);
    bif.extend(texts());
    let answer = |m: &str, v: &[u8]| cat(&[&hostile(m), &ret(v)]);
    let bat = cat(&[
        &name_obj("_HID", &int(0x0A0C_D041)),
        &method("_STA", 0, &ret(&int(0x1F))),
        &method("_BST", 0, &answer("\\MBST", &bst)),
        &method("_BIX", 0, &answer("\\MBIX", &package(20, &bix))),
        &method("_BIF", 0, &answer("\\MBIF", &package(13, &bif))),
    ]);
    let ac = cat(&[
        &name_obj("_HID", &string("ACPI0003")),
        &method("_PSR", 0, &answer("\\MPSR", &int(1))),
    ]);
    let set = |m: &str| method(&format!("\\S{}", &m[2..]), 1, &store(&arg(0), &name(m)));
    let mut parts: Vec<Vec<u8>> = MODES.iter().map(|m| name_obj(m, &int(0))).collect();
    parts.extend(MODES.iter().map(|m| set(m)));
    parts.push(name_obj("\\ZRO", &int(0)));
    parts.push(device("\\_SB.BAT0", &bat));
    parts.push(device("\\_SB.ADP1", &ac));
    parts.push(thermal_zone("\\_TZ.TZ0", &method("_TMP", 0, &answer("\\MTMP", &int(3132)))));
    parts.concat()
}

/// What the readings cost: the most steps one evaluation took, the most
/// sleep one asked for, and how each that failed ended.
#[derive(Default)]
struct Spent {
    steps: u64,
    slept_ms: u64,
    ended: Vec<FaultKind>,
}

struct Laptop {
    r: Rig,
    p: Power,
    tz: Id,
}

impl Laptop {
    fn new() -> Laptop {
        let mut r = Rig::new(&src());
        let probe = &mut r.probe;
        let mut ev = |aml: &mut Aml, id, args| {
            Machine::new(aml, probe, ExecLimits::DEFAULT).evaluate(aml, id, args)
        };
        let p = find(&inventory(&mut r.aml, &mut ev).0);
        assert_eq!((p.batteries.len(), p.adapters.len()), (1, 1));
        let tz = at(&r.aml, "\\_TZ.TZ0").unwrap();
        Laptop { r, p, tz }
    }

    /// Sets `which` (one of `MODES`) to `k`.
    fn mode(&mut self, which: &str, k: u64) {
        let setter = at(&self.r.aml, &format!("\\S{}", &which[2..])).unwrap();
        let probe = &mut self.r.probe;
        Machine::new(&mut self.r.aml, probe, ExecLimits::DEFAULT)
            .evaluate(&mut self.r.aml, setter, vec![Object::Integer(k)])
            .unwrap();
    }

    /// Every reading the capsule takes on its timer, each under the budget
    /// its name gives; the temperature read is returned.
    fn read(&mut self) -> (Option<i32>, Spent) {
        let mut spent = Spent::default();
        let Laptop { r, p, tz } = self;
        let probe = &mut r.probe;
        let mut ev = |aml: &mut Aml, id: Id, args: Vec<Object>| -> Result<Object, Fault> {
            let limits =
                aml.ns.get(id).map_or(ExecLimits::DEFAULT, |e| ExecLimits::for_method(e.seg));
            let before: u64 = probe.slept_ms.iter().sum();
            let mut m = Machine::new(aml, &mut *probe, limits);
            let got = m.evaluate(aml, id, args);
            spent.steps = spent.steps.max(m.steps());
            drop(m);
            let slept = probe.slept_ms.iter().sum::<u64>() - before;
            spent.slept_ms = spent.slept_ms.max(slept);
            if let Err(f) = &got {
                spent.ended.push(f.kind);
            }
            got
        };
        let b = &mut p.batteries[0];
        read_info(b, &mut r.aml, &mut ev).expect("_STA answers");
        read_status(b, &mut r.aml, &mut ev);
        read_adapter(&mut p.adapters[0], &mut r.aml, &mut ev);
        let t = temperature(&mut r.aml, &mut ev, *tz);
        (t, spent)
    }
}

/// Within the status budget: its steps, with the one that crossed it, and
/// its time, with the one sleep of a second that crossed it.
fn within_status(s: &Spent, what: &str) {
    let lim = ExecLimits::STATUS;
    assert!(s.steps <= lim.steps + 1, "{what}: {} steps", s.steps);
    assert!(s.slept_ms <= lim.time_ms + 1000, "{what}: {} ms slept", s.slept_ms);
}

#[test]
fn a_laptop_that_answers_is_read_whole() {
    let mut l = Laptop::new();
    let (t, s) = l.read();
    assert!(s.ended.is_empty(), "{:?}", s.ended);
    let w = word(&l.p);
    assert_eq!(w & 0xFF, 57);
    assert_ne!(w & MINUTES_KNOWN, 0);
    assert_ne!(w & AC_KNOWN, 0);
    assert_eq!(l.p.batteries[0].info.as_ref().and_then(|i| i.cycle_count), Some(3), "from _BIX");
    assert_eq!(t, Some(40_050));
}

#[test]
fn each_reading_that_will_not_end_stops_at_the_status_budget_and_reads_as_unknown() {
    for (k, kind) in [(LOOPS, FaultKind::Steps), (SLEEPS, FaultKind::Time)] {
        let mut l = Laptop::new();
        for m in MODES {
            l.mode(m, k);
        }
        let (t, s) = l.read();
        within_status(&s, &format!("mode {k}"));
        assert_eq!(s.ended, vec![kind; 5], "_BIX, _BIF, _BST, _PSR and _TMP each stopped");
        let b = &l.p.batteries[0];
        assert!(b.present && b.info.is_none() && b.status.is_none(), "{k}");
        assert_eq!(l.p.adapters[0].1, None, "{k}");
        assert_eq!(t, None, "{k}");
        let w = word(&l.p);
        assert_eq!(w & 0xFF, UNKNOWN_PERCENT, "{k}: the charge unknown");
        assert_eq!(w & (MINUTES_KNOWN | AC_KNOWN), 0, "{k}: no time left, the charger unknown");
    }
}

#[test]
fn one_reading_that_will_not_end_costs_only_itself() {
    for m in ["\\MBST", "\\MPSR", "\\MTMP"] {
        let mut l = Laptop::new();
        l.mode(m, LOOPS);
        let (t, s) = l.read();
        within_status(&s, m);
        assert_eq!(s.ended, vec![FaultKind::Steps], "{m}");
        let w = word(&l.p);
        assert_eq!(w & 0xFF == UNKNOWN_PERCENT, m == "\\MBST", "{m}: {w:#x}");
        assert_eq!(w & AC_KNOWN == 0, m == "\\MPSR", "{m}: {w:#x}");
        assert_eq!(t.is_none(), m == "\\MTMP", "{m}");
    }
}

#[test]
fn a_bix_that_will_not_end_leaves_bif_to_give_the_information() {
    for k in [LOOPS, SLEEPS, FAULTS, GARBAGE] {
        let mut l = Laptop::new();
        l.mode("\\MBIX", k);
        let (_, s) = l.read();
        within_status(&s, "_BIX");
        let info = l.p.batteries[0].info.clone().expect("from _BIF");
        assert_eq!(
            (info.design_capacity, info.last_full, info.cycle_count),
            (Some(5000), Some(4500), None)
        );
        assert_eq!(word(&l.p) & 0xFF, 57, "{k}");
    }
}

#[test]
fn a_fault_or_a_string_reads_as_unknown_never_a_wrong_value() {
    for k in [FAULTS, GARBAGE] {
        let mut l = Laptop::new();
        for m in MODES {
            l.mode(m, k);
        }
        let (t, s) = l.read();
        assert_eq!(s.ended.len(), if k == FAULTS { 5 } else { 0 }, "{k}: {:?}", s.ended);
        let b = &l.p.batteries[0];
        assert!(b.info.is_none() && b.status.is_none(), "{k}");
        assert_eq!((l.p.adapters[0].1, t), (None, None), "{k}");
        assert_eq!(word(&l.p) & 0xFF, UNKNOWN_PERCENT, "{k}");
    }
}

#[test]
fn once_firmware_answers_again_every_reading_comes_back() {
    let mut l = Laptop::new();
    for k in [LOOPS, SLEEPS, FAULTS, GARBAGE] {
        for m in MODES {
            l.mode(m, k);
        }
        let (t, _) = l.read();
        assert_eq!((word(&l.p) & 0xFF, t), (UNKNOWN_PERCENT, None), "{k}");
        for m in MODES {
            l.mode(m, 0);
        }
        let (t, s) = l.read();
        assert!(s.ended.is_empty(), "{k}: {:?}", s.ended);
        assert_eq!((word(&l.p) & 0xFF, t), (57, Some(40_050)), "{k}");
        assert_ne!(word(&l.p) & AC_KNOWN, 0, "{k}");
    }
}

/// The capsule picks the budget by the method's name, as these tests do.
#[test]
fn the_capsule_reads_each_under_the_budget_its_name_gives() {
    let eval = include_str!("../../../../capsule_acpi/src/boot/eval.rs");
    let pick = "let limits = aml.ns.get(id).map_or(ExecLimits::DEFAULT, |e| ExecLimits::for_method(e.seg));";
    assert!(eval.lines().any(|l| l.trim() == pick));
    for seg in [*b"_BST", *b"_BIX", *b"_BIF", *b"_PSR", *b"_TMP"] {
        assert_eq!(ExecLimits::for_method(seg), ExecLimits::STATUS, "{seg:?}");
    }
}
