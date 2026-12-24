// NONOS Operating System (AGPL-3.0-or-later)
//! The rings of the ANS against completions a sound controller never
//! writes: one for a tag not out, one again, a tag out of range, one of the
//! other ring or a TCB that stays each stop the rings for good, with no
//! panic, the tag never free and the buffer never given back until the
//! controller is off. So does a command past its deadline, even behind others.

use crate::ans_model::{Dev, Machine};
use crate::ans_read_tests::{buffer, namespace};
use crate::apple::ans_namespace::Namespace;
use crate::apple::ans_queue::{Fault, Queues, Rings, SendError};
use crate::apple::ans_regs::{AnsPort, AnsReg};

const AT: u64 = 0x8000_0000;

/// A machine whose coprocessor runs and whose controller is ready.
pub fn ready() -> Machine {
    let m = Machine::default();
    m.cpu.set(0x10);
    m.ready.set(true);
    m
}

/// A machine with its rings set up, that keeps every command waiting.
pub fn rig() -> (Machine, Queues, Namespace) {
    let m = ready();
    m.hold.set(true);
    let at = |n: u64| AT + n * 0x4000;
    let regs = [(0x28, 0), (0x30, 1), (0x28108, 2), (0xf002, 3), (0xf001, 4), (0x28110, 5)];
    m.regs.borrow_mut().extend(regs.map(|(r, n)| (r, at(n))));
    (m, Queues::new(Rings::at(AT)), namespace(1000))
}

pub fn read(m: &Machine, q: &mut Queues, r: &Namespace, due: u64) -> Result<u8, SendError> {
    let c = r.read(7, buffer(1)).unwrap();
    q.submit(&Dev(m), r, c, due).map_err(|e| e.0)
}

/// `break_it` after two reads went out: the fault it is taken for.
fn faulted(break_it: impl Fn(&Machine)) -> Fault {
    let (m, mut q, r) = rig();
    assert_eq!((read(&m, &mut q, &r, 99), read(&m, &mut q, &r, 99)), (Ok(2), Ok(3)));
    break_it(&m);
    let mut last = q.poll(&Dev(&m), 1);
    while let Ok(Some(_)) = last {
        last = q.poll(&Dev(&m), 1);
    }
    let fault = last.unwrap_err();
    let (out, log) = (q.out(), m.log.borrow().len());
    assert_eq!(q.poll(&Dev(&m), 1).unwrap_err(), fault, "stopped for good");
    assert_eq!(read(&m, &mut q, &r, 99), Err(SendError::Fault(fault)));
    assert_eq!((q.out(), m.log.borrow().len()), (out, log), "nothing released, nothing said");
    fault
}

#[test]
fn a_completion_the_controller_owes_nobody_stops_the_rings() {
    assert_eq!(faulted(|m| m.complete(false, 9, 0)), Fault::NotOut(9), "never out");
    assert_eq!(faulted(|m| m.complete(false, 1, 0)), Fault::NotOut(1), "the tag left out");
    assert_eq!(faulted(|m| m.complete(false, 63, 0)), Fault::NotOut(63));
    for tag in [64, 256 + 2, u16::MAX] {
        assert_eq!(faulted(|m| m.complete(false, tag, 0)), Fault::TagRange(tag));
    }
    assert_eq!(faulted(|m| m.complete(true, 2, 0)), Fault::NotOut(2), "on the admin ring");
    let twice = |m: &Machine| (0..2).for_each(|_| m.complete(false, 2, 0));
    assert_eq!(faulted(twice), Fault::NotOut(2), "completed twice");
}

#[test]
fn a_completion_said_twice_is_not_taken_for_the_next_command() {
    let (m, mut q, r) = rig();
    assert_eq!(read(&m, &mut q, &r, 99), Ok(2));
    m.finish_one();
    assert!(q.poll(&Dev(&m), 1).unwrap().is_some());
    assert_eq!(read(&m, &mut q, &r, 99), Ok(3), "tags go out in turn");
    m.complete(false, 2, 0);
    assert_eq!(q.poll(&Dev(&m), 1), Err(Fault::NotOut(2)));
    assert_eq!(q.out(), 1, "the read still out keeps its buffer");
}

#[test]
fn a_tag_is_free_only_once_its_tcb_is_gone() {
    let (m, mut q, r) = rig();
    for tag in 2..63 {
        assert_eq!(read(&m, &mut q, &r, 99), Ok(tag));
    }
    assert_eq!(read(&m, &mut q, &r, 99), Err(SendError::Busy), "61 tags and no more");
    m.log.borrow_mut().clear();
    assert!(m.finish_one());
    let done = q.poll(&Dev(&m), 1).unwrap().unwrap();
    assert_eq!((done.tag, done.status, done.buffer), (2, 0, Some(buffer(1))));
    assert_eq!(*m.log.borrow(), [(0x28118, 2), (0x100c, 1)], "TCB, then the ring");
    assert_eq!(m.bytes(AT + 5 * 0x4000 + 2 * 128, 128), [0; 128], "names no buffer now");
    assert!(!m.dirty.get(), "and the device was told so");
    assert_eq!(read(&m, &mut q, &r, 99), Ok(2));
    // The TCB of tag 3 stays: its tag and its buffer do too.
    m.complete(false, 3, 0);
    struct Sticky<'a>(Dev<'a>);
    impl AnsPort for Sticky<'_> {
        fn read32(&self, r: AnsReg) -> u32 {
            u32::from(r.offset() == 0x28120)
        }
        fn write32(&self, r: AnsReg, _: u32) {
            assert_eq!(r.offset(), 0x28118, "nothing more is said");
        }
        fn read64(&self, _: AnsReg) -> u64 {
            0
        }
        fn write64(&self, _: AnsReg, _: u64) {}
        fn cpu_control(&self) -> u32 {
            0
        }
        fn set_cpu_control(&self, _: u32) {}
        fn reset(&self, _: bool) -> bool {
            false
        }
        fn store(&self, _: u64, _: &[u8]) {}
        fn load(&self, pa: u64, bytes: &mut [u8]) {
            self.0.load(pa, bytes)
        }
        fn load16(&self, pa: u64) -> u16 {
            self.0.load16(pa)
        }
        fn publish(&self) {}
        fn acquire(&self) {
            self.0.acquire()
        }
    }
    assert_eq!(q.poll(&Sticky(Dev(&m)), 1).unwrap_err(), Fault::Invalidate(3));
    assert_eq!(q.out(), 61);
}
