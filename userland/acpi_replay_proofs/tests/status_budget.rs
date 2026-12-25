// NONOS Operating System (AGPL-3.0-or-later)
//! The status read's budget (`ExecLimits::STATUS`) against every _STA and
//! _PSC of every committed machine, as a boot reaches them: every address
//! space connected, the _INI walk run, under a host whose regions read
//! `fill` and take any write. With every register 0 or every bit set, each
//! ends, the longest taking a tenth of the step budget or less and asking
//! no wait; with every register 0x0F, the methods that poll a bit no
//! register clears stop at the status budget instead of the whole one.
//! The readings taken again on a timer, a battery's _BST, _BIX and _BIF,
//! an adapter's _PSR and a zone's _TMP, run under the same budget: each one
//! of the corpus that ends under the whole budget ends under this one too,
//! and the _PSR that polls for ever stops at it. So do the questions put
//! to firmware, _OSC with each UUID NONOS sends it and _DSM with each UUID,
//! revision and function: each that ends under the whole budget ends under
//! this one, and the _DSM that polls for ever stops at it.

use std::path::Path;

use acpi_replay_proofs::aml::loaded;
use acpi_replay_proofs::corpus;
use nonos_aml::cpu::PROCESSOR_UUID;
use nonos_aml::exec::{ExecLimits, FaultKind, Host, Machine, RegionAccess};
use nonos_aml::load::Aml;
use nonos_aml::namespace::Kind;
use nonos_aml::object::Object;
use nonos_aml::pci_dsm::PCI_DSM_UUID;
use nonos_aml::platform::{PCI_HOST_UUID, PLATFORM_UUID};
use nonos_aml::region::Space;
use nonos_aml::serial::{HID_I2C_DSM_UUID, HID_SPI_DSM_UUID};
use nonos_aml::suspend::{AMD_UUID, INTEL_UUID, MICROSOFT_UUID};
use nonos_aml::tpm_ppi::PPI_UUID;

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

/// The methods that answer a status.
const STATUS: [[u8; 4]; 2] = [*b"_STA", *b"_PSC"];
/// The readings taken again on a timer.
const READINGS: [[u8; 4]; 5] = [*b"_BST", *b"_BIX", *b"_BIF", *b"_PSR", *b"_TMP"];
/// The questions put to firmware.
const QUESTIONS: [[u8; 4]; 2] = [*b"_OSC", *b"_DSM"];
/// capsule_acpi's USB-C _DSM (typec/dsm.rs), in ToUUID's byte order.
const TYPEC_UUID: [u8; 16] = [
    0xC2, 0x98, 0x83, 0x6F, 0xA4, 0x7C, 0xE4, 0x11, 0xAD, 0x36, 0x63, 0x10, 0x42, 0xB5, 0x00, 0x8F,
];

/// A method asked with no arguments.
fn none(_: [u8; 4]) -> Vec<Vec<Object>> {
    vec![vec![]]
}

/// _OSC asked as a query and as a commit under each UUID NONOS sends it;
/// _DSM asked each function 0 to 9 at revisions 0 to 2 under each UUID.
fn asked(seg: [u8; 4]) -> Vec<Vec<Object>> {
    let buf = |b: &[u8]| Object::buffer(b.to_vec());
    let mut calls = Vec::new();
    if seg == *b"_OSC" {
        for uuid in [PLATFORM_UUID, PCI_HOST_UUID, PROCESSOR_UUID] {
            for query in [1u32, 0] {
                let words: Vec<u8> =
                    [query, 0x1F, 0x1D].iter().flat_map(|w| w.to_le_bytes()).collect();
                calls.push(vec![buf(&uuid), Object::Integer(1), Object::Integer(3), buf(&words)]);
            }
        }
        return calls;
    }
    let uuids = [
        PCI_DSM_UUID,
        HID_I2C_DSM_UUID,
        HID_SPI_DSM_UUID,
        AMD_UUID,
        INTEL_UUID,
        MICROSOFT_UUID,
        PPI_UUID,
        TYPEC_UUID,
    ];
    for uuid in uuids {
        for rev in 0..3 {
            for f in 0..10 {
                let args = vec![buf(&uuid), Object::Integer(rev), Object::Integer(f)];
                calls.push([args, vec![Object::package(vec![])]].concat());
            }
        }
    }
    calls
}

struct Ran {
    ended: usize,
    /// Each call that ended, by machine, namespace id and call.
    which: Vec<(usize, u32, usize)>,
    most_steps: u64,
    most_us: u64,
    at_budget: Vec<FaultKind>,
    /// The most steps one that stopped at its budget took.
    stopped_steps: u64,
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
    run(value, &STATUS, ExecLimits::for_method, none)
}

/// Every method named in `segs` of every committed machine, each under the
/// budget `limits` gives its name, with each set of arguments `calls` gives.
fn run(
    value: u64,
    segs: &[[u8; 4]],
    limits: fn([u8; 4]) -> ExecLimits,
    calls: fn([u8; 4]) -> Vec<Vec<Object>>,
) -> Ran {
    let machines = corpus::read(Path::new("corpus")).expect("the committed corpus");
    let mut ran = Ran {
        ended: 0,
        which: Vec::new(),
        most_steps: 0,
        most_us: 0,
        at_budget: Vec::new(),
        stopped_steps: 0,
    };
    for (n, m) in machines.iter().enumerate() {
        let blocks: Vec<Vec<u8>> = ["DSDT", "SSDT"]
            .iter()
            .flat_map(|s| m.tables.iter().filter(move |t| t.sig == *s))
            .map(|t| t.bytes.clone())
            .collect();
        let mut aml = booted(&blocks, value);
        let status = |aml: &Aml, id: u32| {
            aml.ns
                .get(id)
                .is_some_and(|e| segs.contains(&e.seg) && matches!(e.kind, Kind::Method(_)))
        };
        let ids: Vec<u32> = (0..aml.ns.len() as u32).filter(|&id| status(&aml, id)).collect();
        for id in ids {
            let seg = aml.ns.get(id).map(|e| e.seg).unwrap();
            for (c, args) in calls(seg).into_iter().enumerate() {
                let mut host = fill(value);
                let mut mach = Machine::new(&mut aml, &mut host, limits(seg));
                let r = mach.evaluate(&mut aml, id, args);
                let steps = mach.steps();
                drop(mach);
                match r {
                    Ok(_) => {
                        ran.ended += 1;
                        ran.which.push((n, id, c));
                        ran.most_steps = ran.most_steps.max(steps);
                        ran.most_us = ran.most_us.max(host.asked_us);
                    }
                    Err(f) if matches!(f.kind, FaultKind::Steps | FaultKind::Time) => {
                        ran.at_budget.push(f.kind);
                        ran.stopped_steps = ran.stopped_steps.max(steps);
                    }
                    Err(_) => {}
                }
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

/// Fills that keep the corpus's battery and charger reads reading longest
/// (0x0F, 0x80) or polling for ever (0, 0x0F, 0x80).
const FILLS: [u64; 4] = [0, u64::MAX, 0x0F, 0x80];

#[test]
fn every_reading_that_ends_under_the_whole_budget_ends_under_the_status_one() {
    for value in FILLS {
        let whole = run(value, &READINGS, |_| ExecLimits::DEFAULT, none);
        let short = run(value, &READINGS, ExecLimits::for_method, none);
        assert!(short.ended >= 20, "{value:#x}: {} ended", short.ended);
        assert_eq!(short.which, whole.which, "{value:#x}: none lost to the shorter budget");
        assert!(
            short.most_steps * 3 <= ExecLimits::STATUS.steps,
            "{value:#x}: {} steps",
            short.most_steps
        );
        assert_eq!(short.most_us, 0, "{value:#x}: no reading waits");
        println!(
            "fill {value:#x}: {} readings ended, most {} steps",
            short.ended, short.most_steps
        );
    }
}

#[test]
fn a_reading_that_polls_for_ever_stops_at_the_status_budget() {
    for value in [0, 0x0F, 0x80] {
        let whole = run(value, &READINGS, |_| ExecLimits::DEFAULT, none);
        let short = run(value, &READINGS, ExecLimits::for_method, none);
        assert!(!short.at_budget.is_empty(), "{value:#x}: the corpus holds such a poll");
        assert_eq!(short.at_budget.len(), whole.at_budget.len(), "{value:#x}");
        assert!(short.at_budget.iter().all(|k| *k == FaultKind::Steps), "{:?}", short.at_budget);
        let stopped = short.stopped_steps;
        assert!(stopped <= ExecLimits::STATUS.steps + 1, "{value:#x}: {stopped} steps");
        assert!(whole.stopped_steps > ExecLimits::STATUS.steps, "{value:#x}: the whole budget");
    }
}

#[test]
fn every_question_that_ends_under_the_whole_budget_ends_under_the_status_one() {
    for value in FILLS {
        let whole = run(value, &QUESTIONS, |_| ExecLimits::DEFAULT, asked);
        let short = run(value, &QUESTIONS, ExecLimits::for_method, asked);
        assert!(short.ended > 30_000, "{value:#x}: {} ended", short.ended);
        assert_eq!(short.which, whole.which, "{value:#x}: none lost to the shorter budget");
        let most = short.most_steps;
        assert!(most * 5 <= ExecLimits::STATUS.steps, "{value:#x}: {most} steps");
        assert_eq!(short.most_us, 0, "{value:#x}: no question waits");
        assert_eq!(short.at_budget.len(), whole.at_budget.len(), "{value:#x}");
        let stopped = short.stopped_steps;
        assert!(stopped <= ExecLimits::STATUS.steps + 1, "{value:#x}: {stopped} steps");
    }
}

#[test]
fn a_dsm_that_polls_for_ever_stops_at_the_status_budget() {
    for value in [0x0F, u64::MAX] {
        let short = run(value, &QUESTIONS, ExecLimits::for_method, asked);
        assert!(!short.at_budget.is_empty(), "{value:#x}: the corpus holds such a poll");
        assert!(short.at_budget.iter().all(|k| *k == FaultKind::Steps), "{:?}", short.at_budget);
        assert!(short.stopped_steps <= ExecLimits::STATUS.steps + 1, "{value:#x}");
    }
}

#[test]
fn status_reads_timed_readings_and_questions_take_the_status_budget() {
    for seg in STATUS.into_iter().chain(READINGS).chain(QUESTIONS) {
        assert_eq!(ExecLimits::for_method(seg), ExecLimits::STATUS, "{seg:?}");
    }
    for seg in [*b"_PS0", *b"_PS3", *b"_INI", *b"_ON_", *b"_OFF", *b"_REG", *b"_CRT", *b"_Q66"] {
        assert_eq!(ExecLimits::for_method(seg), ExecLimits::DEFAULT);
    }
    let s = ExecLimits::STATUS;
    assert!(s.steps < ExecLimits::DEFAULT.steps && s.time_ms < ExecLimits::DEFAULT.time_ms);
    let eval = include_str!("../../capsule_acpi/src/boot/eval.rs");
    assert!(eval.contains("ExecLimits::for_method(e.seg)"), "the capsule picks it by name");
}
