// NONOS Operating System (AGPL-3.0-or-later)
//! The status read's budget (`ExecLimits::STATUS`) against every _STA and
//! _PSC of every committed machine, as a boot reaches them: every address
//! space connected, the _INI walk run, under a host whose regions read
//! `fill` and take any write. With every register 0 or every bit set, each
//! ends, the longest taking a tenth of the step budget or less and asking
//! no wait; with every register 0x0F, the methods that poll a bit no
//! register clears stop at the status budget instead of the whole one.

use std::path::Path;

use acpi_replay_proofs::aml::loaded;
use acpi_replay_proofs::corpus;
use nonos_aml::exec::{ExecLimits, FaultKind, Host, Machine, RegionAccess};
use nonos_aml::load::Aml;
use nonos_aml::namespace::Kind;
use nonos_aml::object::Object;
use nonos_aml::region::Space;

struct Fill {
    value: u64,
    asked_us: u64,
    clock: u64,
}

impl Host for Fill {
    fn sleep(&mut self, ms: u64) {
        self.asked_us += ms * 1000;
        self.clock += ms * 10_000;
    }
    fn stall(&mut self, us: u64) {
        self.asked_us += us;
        self.clock += us * 10;
    }
    fn timer(&mut self) -> u64 {
        self.clock += 10;
        self.clock
    }
    fn debug(&mut self, _: &Object) {}
    fn fatal(&mut self, _: u8, _: u32, _: u64) {}
    fn region_read(&mut self, _: &RegionAccess<'_>) -> Option<u64> {
        Some(self.value)
    }
    fn region_write(&mut self, _: &RegionAccess<'_>, _: u64) -> bool {
        true
    }
    fn transaction(
        &mut self,
        _: &RegionAccess<'_>,
        _: [u8; 3],
        _: Option<&[u8]>,
        _: &mut Vec<u8>,
    ) -> bool {
        false
    }
    fn gpio(&mut self, _: &[u8], _: u32, _: u32, _: Option<u64>) -> Option<u64> {
        Some(self.value & 1)
    }
    fn table(&mut self, _: &[u8], _: &[u8], _: &[u8]) -> Option<Vec<u8>> {
        None
    }
    fn admit_table(&mut self, _: &[u8]) -> bool {
        false
    }
    fn lock_word(&mut self, _: u32, _: u32) -> Option<u32> {
        Some(0)
    }
    fn lock_released(&mut self) {}
}

struct Ran {
    ended: usize,
    most_steps: u64,
    most_us: u64,
    at_budget: Vec<FaultKind>,
}

fn fill(value: u64) -> Fill {
    Fill { value, asked_us: 0, clock: 0 }
}

fn booted(blocks: &[Vec<u8>], value: u64) -> Aml {
    let (mut aml, _) = loaded(blocks);
    let mut host = fill(value);
    let mut m = Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT);
    for sp in 0..=8 {
        let _ = m.connect(&mut aml, Space(sp));
    }
    let mut host = fill(value);
    let mut ev = |aml: &mut Aml, id, args| {
        Machine::new(aml, &mut host, ExecLimits::DEFAULT).evaluate(aml, id, args)
    };
    let _ = nonos_aml::platform::initialize(&mut aml, &mut ev);
    aml
}

fn run_all(value: u64) -> Ran {
    let machines = corpus::read(Path::new("corpus")).expect("the committed corpus");
    let mut ran = Ran { ended: 0, most_steps: 0, most_us: 0, at_budget: Vec::new() };
    for m in &machines {
        let blocks: Vec<Vec<u8>> = ["DSDT", "SSDT"]
            .iter()
            .flat_map(|s| m.tables.iter().filter(move |t| t.sig == *s))
            .map(|t| t.bytes.clone())
            .collect();
        let mut aml = booted(&blocks, value);
        let status = |aml: &Aml, id: u32| {
            aml.ns.get(id).is_some_and(|e| {
                (e.seg == *b"_STA" || e.seg == *b"_PSC") && matches!(e.kind, Kind::Method(_))
            })
        };
        let ids: Vec<u32> = (0..aml.ns.len() as u32).filter(|&id| status(&aml, id)).collect();
        for id in ids {
            let seg = aml.ns.get(id).map(|e| e.seg).unwrap();
            let mut host = fill(value);
            let mut mach = Machine::new(&mut aml, &mut host, ExecLimits::for_method(seg));
            let r = mach.evaluate(&mut aml, id, vec![]);
            let steps = mach.steps();
            drop(mach);
            match r {
                Ok(_) => {
                    ran.ended += 1;
                    ran.most_steps = ran.most_steps.max(steps);
                    ran.most_us = ran.most_us.max(host.asked_us);
                }
                Err(f) if matches!(f.kind, FaultKind::Steps | FaultKind::Time) => {
                    ran.at_budget.push(f.kind)
                }
                Err(_) => {}
            }
        }
    }
    ran
}

#[test]
fn every_status_read_of_the_corpus_ends_well_inside_its_budget() {
    for value in [0, u64::MAX] {
        let r = run_all(value);
        assert!(r.ended > 300, "{value:#x}: {} ended", r.ended);
        assert!(r.at_budget.is_empty(), "{value:#x}: {:?} at the budget", r.at_budget);
        assert!(
            r.most_steps * 10 <= ExecLimits::STATUS.steps,
            "{value:#x}: {} steps",
            r.most_steps
        );
        assert_eq!(r.most_us, 0, "{value:#x}: no status read waits");
        println!("fill {value:#x}: {} ended, most {} steps", r.ended, r.most_steps);
    }
}

#[test]
fn a_status_read_that_polls_for_ever_stops_at_the_status_budget() {
    let r = run_all(0x0F);
    assert!(!r.at_budget.is_empty(), "the corpus holds such polls");
    assert!(r.at_budget.iter().all(|k| *k == FaultKind::Steps), "{:?}", r.at_budget);
    assert!(r.most_steps * 10 <= ExecLimits::STATUS.steps, "{} steps", r.most_steps);
}

#[test]
fn only_sta_and_psc_take_the_status_budget() {
    assert_eq!(ExecLimits::for_method(*b"_STA"), ExecLimits::STATUS);
    assert_eq!(ExecLimits::for_method(*b"_PSC"), ExecLimits::STATUS);
    for seg in [*b"_PS0", *b"_PS3", *b"_INI", *b"_BST", *b"_ON_", *b"_OFF", *b"_REG"] {
        assert_eq!(ExecLimits::for_method(seg), ExecLimits::DEFAULT);
    }
    let s = ExecLimits::STATUS;
    assert!(s.steps < ExecLimits::DEFAULT.steps && s.time_ms < ExecLimits::DEFAULT.time_ms);
    let eval = include_str!("../../capsule_acpi/src/boot/eval.rs");
    assert!(eval.contains("ExecLimits::for_method(e.seg)"), "the capsule picks it by name");
}
