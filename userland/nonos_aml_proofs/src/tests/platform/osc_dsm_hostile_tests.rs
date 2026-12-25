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

//! A PCI host bridge's _OSC and _DSM, and a processor's _OSC, made to loop
//! for ever, sleep for ever, fault, answer a string, a buffer too short or
//! one of four kibibytes, each run under the budget its name gives, as
//! capsule_acpi's boot/eval.rs picks it. Each stops at the status budget,
//! a tenth of a million steps or a second and a half of sleep; the _OSC is
//! refused or grants nothing, the _DSM offers nothing and gives no
//! register, never a wrong one; once firmware answers again, the _OSC
//! grants what was asked and the _DSM offers its functions.

use crate::consts::at;
use crate::cpu::{processor_osc, ProcessorOsc};
use crate::enc::*;
use crate::exec::{ExecLimits, Fault, FaultKind, Machine};
use crate::load::Aml;
use crate::namespace::Id;
use crate::object::Object;
use crate::pci_dsm::offered;
use crate::platform::{negotiate, OscError, PCI_HOST_UUID};
use crate::probe::Probe;
use crate::run::boot;
use crate::serial::descriptor_register;

const LOOPS: u64 = 1;
const SLEEPS: u64 = 2;
const FAULTS: u64 = 3;
const STRING: u64 = 4;
const SHORT: u64 = 5;
const LONG: u64 = 6;
const HOSTILE: [u64; 6] = [LOOPS, SLEEPS, FAULTS, STRING, SHORT, LONG];
const ASKED: [u32; 3] = [0, 0x1F, 0x1D];

/// What `mode` names makes the method do before its own answer; `short`
/// is the too-short buffer it answers for SHORT.
fn hostile(mode: &str, short: &[u8]) -> Vec<u8> {
    let is = |k: u64| e(0x93, &[&name(mode), &int(k)]);
    let forever = pkg(0xA2, &cat(&[&int(1), &[0xA3]]));
    let sleeps = pkg(0xA2, &cat(&[&int(1), &e(0x5B22, &[&int(1000)])]));
    let divide = e(0x78, &[&int(1), &name("\\ZRO"), &[0], &[0]]);
    cat(&[
        &if_(&is(LOOPS), &forever),
        &if_(&is(SLEEPS), &sleeps),
        &if_(&is(FAULTS), &divide),
        &if_(&is(STRING), &ret(&string("garbage"))),
        &if_(&is(SHORT), &ret(short)),
        &if_(&is(LONG), &ret(&buffer(0x1000, &[]))),
    ])
}

/// _OSC grants what it is asked; _DSM offers functions 0 and 1, and gives
/// register 0x20 for function 1. The too-short _OSC answer is two words,
/// one fewer than the host bridge sends and as many as the processor does.
fn src() -> Vec<u8> {
    let osc = cat(&[&hostile("\\MOSC", &buffer(8, &[0; 8])), &ret(&arg(3))]);
    let f = |n: u64| e(0x93, &[&arg(2), &int(n)]);
    let dsm = cat(&[
        &hostile("\\MDSM", &buffer(0, &[])),
        &if_(&f(0), &ret(&buffer(1, &[0x03]))),
        &if_(&f(1), &ret(&int(0x20))),
        &ret(&buffer(1, &[0])),
    ]);
    let set = |m: &str| method(&format!("\\S{}", &m[2..]), 1, &store(&arg(0), &name(m)));
    cat(&[
        &name_obj("\\MOSC", &int(0)),
        &name_obj("\\MDSM", &int(0)),
        &set("\\MOSC"),
        &set("\\MDSM"),
        &name_obj("\\ZRO", &int(0)),
        &device(
            "\\_SB.PCI0",
            &cat(&[
                &name_obj("_HID", &int(0x080A_D041)),
                &method("_OSC", 4, &osc),
                &method("_DSM", 4, &dsm),
            ]),
        ),
        &processor("\\_SB.CPU0", 0, 0, 0, &method("_OSC", 4, &osc)),
    ])
}

/// The most steps and sleep one evaluation took, and how each that failed
/// ended.
#[derive(Default)]
struct Spent {
    steps: u64,
    slept_ms: u64,
    ended: Vec<FaultKind>,
}

/// What the firmware answered, as NONOS reads it.
#[derive(Debug, PartialEq)]
struct Read {
    host_osc: Result<Vec<u32>, OscError>,
    cpu_osc: ProcessorOsc,
    dsm: Option<(u64, u64)>,
    register: Option<u16>,
}

struct Rig {
    aml: Aml,
    probe: Probe,
    pci: Id,
    cpu: Id,
}

impl Rig {
    fn new() -> Rig {
        let (aml, _) = boot(&src(), 2);
        let (pci, cpu) = (at(&aml, "\\_SB.PCI0").unwrap(), at(&aml, "\\_SB.CPU0").unwrap());
        Rig { aml, probe: Probe::default(), pci, cpu }
    }

    fn mode(&mut self, which: &str, k: u64) {
        let setter = at(&self.aml, &format!("\\S{}", &which[2..])).unwrap();
        Machine::new(&mut self.aml, &mut self.probe, ExecLimits::DEFAULT)
            .evaluate(&mut self.aml, setter, vec![Object::Integer(k)])
            .unwrap();
    }

    /// The host bridge's _OSC and _DSM, the processor's _OSC, each under
    /// the budget its name gives.
    fn read(&mut self) -> (Read, Spent) {
        let mut spent = Spent::default();
        let Rig { aml, probe, pci, cpu } = self;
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
        let osc = aml.ns.child(*pci, *b"_OSC").unwrap();
        let host_osc = negotiate(aml, &mut ev, osc, (&PCI_HOST_UUID, 1), &ASKED);
        let cpu_osc = processor_osc(aml, &mut ev, *cpu, 0x1F);
        let dsm = offered(aml, &mut ev, *pci);
        let register = descriptor_register(aml, &mut ev, *pci);
        (Read { host_osc, cpu_osc, dsm, register }, spent)
    }
}

fn within_status(s: &Spent, what: &str) {
    let lim = ExecLimits::STATUS;
    assert!(s.steps <= lim.steps + 1, "{what}: {} steps", s.steps);
    assert!(s.slept_ms <= lim.time_ms + 1000, "{what}: {} ms slept", s.slept_ms);
}

/// Refused, or granting nothing: never a control that was not granted.
fn grants_nothing(r: &Read) -> bool {
    let host = match &r.host_osc {
        Err(_) => true,
        Ok(w) => w[1..].iter().all(|w| *w == 0),
    };
    let cpu = matches!(r.cpu_osc, ProcessorOsc::Refused(_) | ProcessorOsc::Granted(0));
    host && cpu
}

#[test]
fn firmware_that_answers_is_read_whole() {
    let mut r = Rig::new();
    let (got, s) = r.read();
    assert!(s.ended.is_empty(), "{:?}", s.ended);
    assert_eq!(got.host_osc.map(|w| w[1..].to_vec()), Ok(ASKED[1..].to_vec()));
    assert_eq!(got.cpu_osc, ProcessorOsc::Granted(0x1F));
    assert_eq!(got.dsm.map(|(_, mask)| mask), Some(0x03));
    assert_eq!(got.register, Some(0x20));
}

#[test]
fn an_osc_or_dsm_that_will_not_end_stops_at_the_status_budget() {
    for (k, kind) in [(LOOPS, FaultKind::Steps), (SLEEPS, FaultKind::Time)] {
        let mut r = Rig::new();
        r.mode("\\MOSC", k);
        r.mode("\\MDSM", k);
        let (got, s) = r.read();
        within_status(&s, &format!("mode {k}"));
        assert!(s.ended.len() >= 4 && s.ended.iter().all(|e| *e == kind), "{k}: {:?}", s.ended);
        assert!(grants_nothing(&got), "{k}: {got:?}");
        assert_eq!((got.dsm, got.register), (None, None), "{k}");
    }
}

#[test]
fn each_hostile_answer_is_refused_or_grants_nothing() {
    for k in HOSTILE {
        let mut r = Rig::new();
        r.mode("\\MOSC", k);
        r.mode("\\MDSM", k);
        let (got, s) = r.read();
        within_status(&s, &format!("mode {k}"));
        assert!(grants_nothing(&got), "{k}: {got:?}");
        assert_eq!((got.dsm, got.register), (None, None), "{k}");
        if [STRING, SHORT].contains(&k) {
            assert_eq!(got.host_osc, Err(OscError::Shape), "{k}");
        }
    }
}

#[test]
fn one_that_will_not_end_costs_only_itself() {
    let mut r = Rig::new();
    r.mode("\\MDSM", LOOPS);
    let (got, s) = r.read();
    within_status(&s, "_DSM");
    assert!(s.ended.iter().all(|e| *e == FaultKind::Steps), "{:?}", s.ended);
    assert_eq!(got.cpu_osc, ProcessorOsc::Granted(0x1F), "the _OSC untouched");
    assert!(got.host_osc.is_ok());
    let mut r = Rig::new();
    r.mode("\\MOSC", LOOPS);
    let (got, _) = r.read();
    assert_eq!((got.dsm.map(|(_, m)| m), got.register), (Some(0x03), Some(0x20)), "the _DSM");
}

#[test]
fn once_firmware_answers_again_both_come_back() {
    let mut r = Rig::new();
    for k in HOSTILE {
        r.mode("\\MOSC", k);
        r.mode("\\MDSM", k);
        let (got, _) = r.read();
        assert!(grants_nothing(&got), "{k}");
        r.mode("\\MOSC", 0);
        r.mode("\\MDSM", 0);
        let (got, s) = r.read();
        assert!(s.ended.is_empty(), "{k}: {:?}", s.ended);
        assert_eq!(got.cpu_osc, ProcessorOsc::Granted(0x1F), "{k}");
        assert_eq!((got.dsm.map(|(_, m)| m), got.register), (Some(0x03), Some(0x20)), "{k}");
    }
}

#[test]
fn osc_and_dsm_take_the_status_budget() {
    for seg in [*b"_OSC", *b"_DSM"] {
        assert_eq!(ExecLimits::for_method(seg), ExecLimits::STATUS, "{seg:?}");
    }
}
