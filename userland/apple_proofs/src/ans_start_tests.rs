// NONOS Operating System (AGPL-3.0-or-later)
//! The start of the ANS against the model machine: the registers written in
//! the order of Linux on each chip, reads served from the disk once live, and
//! a stop that leaves nothing mapped and no memory held. A machine this
//! kernel has no source for starts nothing.

use crate::ans_model::{Break, Dev, Frames, Machine, BLOCKS};
use crate::ans_read_tests::{at, buffer, PAGE};
use crate::apple::ans_regs::{AnsModel, ModelError};
use crate::apple::ans_start::{Ans, Ended, Phase, Why};
use crate::apple::sart::Sart;
use crate::apple::sart_memory::SartMemory;

pub const T8103: &[u8] = b"apple,t8103-nvme-ans2";
pub const T8132: &[u8] = b"apple,t8132-nvme-ans2";

pub type Rig<'a> = Ans<Dev<'a>, Dev<'a>, Dev<'a>, Frames<'a>>;

/// A start over `m`, whose SART holds one entry of the firmware.
pub fn begin<'a>(m: &'a Machine, chip: &[u8]) -> Rig<'a> {
    m.sart.borrow_mut().extend([(0, 0xff), (0x40, 0x100), (0x80, 0x10)]);
    let sart = Sart::probe(Dev(m), b"apple,t6000-sart").unwrap();
    let model = AnsModel::select(chip).unwrap();
    Ans::new(Dev(m), Dev(m), model, SartMemory::new(sart, m.frames()), 0).unwrap()
}

/// Advance a millisecond at a time until it is live or down.
pub fn settle(a: &mut Rig, now: &mut u64) -> Phase {
    for _ in 0..100_000 {
        *now += 1;
        if matches!(a.advance(*now), Phase::Live | Phase::Down) {
            return a.phase();
        }
    }
    panic!("never settled: {:?}", a.phase());
}

pub fn live(m: &Machine, broken: Option<Break>) -> (Rig<'_>, u64) {
    let (mut a, mut now) = (begin(m, T8132), 0);
    m.broken.set(broken);
    assert_eq!(settle(&mut a, &mut now), Phase::Live);
    (a, now)
}

const AT: u64 = 0x8_0000_0000;

#[test]
fn each_chip_is_started_in_linuxs_order() {
    let run = |n: u64| AT + n * 0x4000;
    let ring = |t: u64| vec![(0x2490c, 0), (0x28118, 0), (0x1004, t)];
    let set_up = [
        (0x28100, 63),
        (0x24, 0x1_0001),
        (0x28, run(0)),
        (0x30, run(1)),
        (0x28108, run(2)),
        (0x28110, run(5)),
        (0x14, 0x46_0001),
    ];
    for (model, t8132) in [(T8103, false), (T8132, true)] {
        let m = Machine::default();
        let mut a = begin(&m, model);
        assert_eq!(settle(&mut a, &mut 0), Phase::Live);
        let mut want = vec![(0x24908, 1)];
        want.extend((!t8132).then_some((0x1210, 64 << 16 | 64)));
        want.extend(set_up);
        // Identify, the completion ring, the submission ring.
        want.extend([ring(1), ring(0), ring(1)].concat());
        if t8132 {
            want.extend([(0x1208, run(4)), (0x1200, run(3)), (0x1210, 63 << 16 | 63)]);
        }
        assert_eq!(*m.log.borrow(), want);
        assert_eq!((m.cpu.get(), m.sart_live().len()), (0x10, 3), "two buffers and the firmware's");
        assert_eq!(a.namespace().map(|n| n.blocks()), Some(BLOCKS));
    }
}

#[test]
fn reads_are_served_from_the_disk_and_a_stop_leaves_nothing() {
    let m = Machine::default();
    let (mut a, mut now) = live(&m, None);
    m.disk.borrow_mut().extend([(7, 0x5a), (8, 0xa5)]);
    let c = a.namespace().unwrap().read(7, buffer(2)).unwrap();
    a.submit(c, now + 9).unwrap();
    let done = a.poll(now).unwrap().unwrap();
    assert_eq!((done.status, done.buffer), (0, at(PAGE, 8192)));
    assert_eq!((m.bytes(PAGE, 1), m.bytes(PAGE + 4096, 1)), (vec![0x5a], vec![0xa5]));
    let late = a.namespace().unwrap().read(7, buffer(1)).unwrap();
    a.stop(now);
    assert!(a.namespace().is_none() && a.submit(late, now + 9).is_err());
    m.log.borrow_mut().clear();
    assert_eq!(settle(&mut a, &mut now), Phase::Down);
    assert_eq!(*m.log.borrow(), [(0x14, 0x46_4001), (0x14, 0x46_0000)], "shut down, then off");
    assert_eq!(a.ended(), Some(Ended { why: Why::Asked, kept: 0, rings_kept: false }));
    assert_eq!((m.sart_live().len(), a.memory().frames().out.len()), (1, 0));
    assert!(m.asleep.get() && m.cpu.get() == 0);
}

#[test]
fn a_controller_without_a_source_is_refused() {
    let ioq = |name| AnsModel::select(name).map(AnsModel::ioq_registers);
    assert_eq!((ioq(T8103), ioq(b"apple,nvme-ans2"), ioq(T8132)), (Ok(false), Ok(false), Ok(true)));
    assert_eq!(AnsModel::select(b"apple,t8015-nvme-ans2"), Err(ModelError::NoNvmmu));
    for m5 in [&b"iop,ascwrap-v6"[..], b"apple,t8142-nvme-ans2", b""] {
        assert_eq!(AnsModel::select(m5), Err(ModelError::Unknown));
    }
}
