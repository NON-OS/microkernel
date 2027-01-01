// NONOS Operating System (AGPL-3.0-or-later)
//! The edges of the start and the stop of the ANS: no memory for the rings,
//! or memory no ring may lie in; a poll before it is live; a clock that
//! goes back; and a controller that never shuts down or never goes off,
//! which is told so once while RTKit is still served.

use crate::ans_model::{Break, Dev, Machine};
use crate::ans_start_tests::{begin, live, settle, T8132};
use crate::apple::ans_regs::AnsModel;
use crate::apple::ans_start::{Ans, Ended, Phase, Step, Undo, Why, SHUTDOWN_MS, TURNS_MAX};
use crate::apple::coproc_memory_types::DmaFrames;
use crate::apple::sart::Sart;
use crate::apple::sart_memory::SartMemory;
use std::cell::RefCell;

/// Frames that answer one address, and keep what was asked of them.
struct Odd<'a> {
    pa: Option<u64>,
    back: &'a RefCell<Vec<(u64, u64)>>,
}

impl DmaFrames for Odd<'_> {
    fn take(&mut self, _len: u64) -> Option<u64> {
        self.pa
    }

    fn write(&mut self, _pa: u64, _bytes: &[u8]) {
        panic!("the SSD is lent no file");
    }

    fn give_back(&mut self, pa: u64, len: u64) {
        self.back.borrow_mut().push((pa, len));
    }
}

/// Whether a start is made over such frames, and what they were given back.
fn over(pa: Option<u64>) -> (bool, Vec<(u64, u64)>) {
    let (m, back) = (Machine::default(), RefCell::default());
    m.sart.borrow_mut().extend([(0, 0xff), (0x40, 0x100), (0x80, 0x10)]);
    let sart = Sart::probe(Dev(&m), b"apple,t6000-sart").unwrap();
    let memory = SartMemory::new(sart, Odd { pa, back: &back });
    let model = AnsModel::select(T8132).unwrap();
    let made = Ans::new(Dev(&m), Dev(&m), model, memory, 0).is_some();
    assert!(m.log.borrow().is_empty() && m.sart_live().len() == 1, "nothing touched yet");
    (made, back.take())
}

#[test]
fn rings_lie_only_in_whole_aligned_memory() {
    const LEN: u64 = 7 * 0x4000;
    assert_eq!(over(Some(0x8_0000_0000)), (true, vec![]));
    assert_eq!(over(None), (false, vec![]), "no memory");
    for pa in [0, 0x8_0000_1000, 0x8_0000_0001, !0x3fff, 0u64.wrapping_sub(LEN)] {
        assert_eq!(over(Some(pa)), (false, vec![(pa, LEN)]), "{pa:#x}");
    }
}

#[test]
fn a_poll_before_it_is_live_says_so_and_changes_nothing() {
    let m = Machine::default();
    let mut a = begin(&m, T8132);
    assert_eq!(a.poll(0), Err(Why::Asked));
    assert_eq!(a.phase(), Phase::Up(Step::Cpu));
    a.advance(1);
    let waiting = m.to_ap.borrow().len();
    assert_eq!((a.poll(1), a.phase()), (Err(Why::Asked), Phase::Up(Step::Rtkit)));
    assert_eq!(m.to_ap.borrow().len(), waiting, "no message taken by it");
}

#[test]
fn a_clock_that_goes_back_ends_every_wait() {
    let m = Machine::default();
    let mut a = begin(&m, T8132);
    m.broken.set(Some(Break::NoHello));
    // Between two times it has already said, it never counts as moving.
    let ends = (0..3 * TURNS_MAX).any(|n| a.advance(10 + u64::from(n % 2)) == Phase::Down);
    assert!(ends, "still {:?}", a.phase());
}

#[test]
fn one_that_never_goes_off_is_told_once_and_rtkit_is_served() {
    let m = Machine::default();
    let (mut a, mut now) = live(&m, Some(Break::NeverOff));
    m.log.borrow_mut().clear();
    a.stop(now);
    while a.phase() != Phase::Undoing(Undo::Disable) {
        now += 1;
        a.advance(now);
    }
    // IOP power said again, as it may be at any time.
    m.to_ap.borrow_mut().push_back(((7 << 52) | 0x20, 0));
    for _ in 0..5 {
        now += 1;
        assert_eq!(a.advance(now), Phase::Undoing(Undo::Disable));
    }
    assert!(m.to_ap.borrow().is_empty(), "left unread");
    while a.phase() != Phase::Down {
        now += 1;
        a.advance(now);
    }
    assert_eq!(*m.log.borrow(), [(0x14, 0x46_4001), (0x14, 0x46_0000)]);
}

#[test]
fn a_shutdown_that_never_ends_is_followed_by_the_disable() {
    let m = Machine::default();
    let (mut a, now) = live(&m, Some(Break::NeverShut));
    m.log.borrow_mut().clear();
    a.stop(now);
    assert_eq!(a.advance(now + SHUTDOWN_MS - 1), Phase::Undoing(Undo::Shutdown));
    assert_eq!(a.advance(now + SHUTDOWN_MS), Phase::Undoing(Undo::Disable));
    assert_eq!(settle(&mut a, &mut (now + SHUTDOWN_MS)), Phase::Down);
    assert_eq!(*m.log.borrow(), [(0x14, 0x46_4001), (0x14, 0x46_0000)], "each told once");
    assert_eq!(a.ended(), Some(Ended { why: Why::Asked, kept: 0, rings_kept: false }));
    assert_eq!((m.sart_live().len(), a.memory().frames().out.len()), (1, 0));
}
