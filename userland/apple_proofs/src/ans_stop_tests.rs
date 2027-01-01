// NONOS Operating System (AGPL-3.0-or-later)
//! A fault at every step of the start of the ANS, and at every step of its
//! stop: it always comes down within its bounds, the SART never keeps an
//! entry of this kernel, and memory is given back unless something could
//! not be seen to stop, which is said. So it is when the coprocessor crashes
//! with a read out. A clock that stands still ends too.

use crate::ans_model::{Break, Machine};
use crate::ans_read_tests::buffer;
use crate::ans_start_tests::{begin, live, settle, Rig, T8103, T8132};
use crate::apple::ans_namespace::BadNamespace;
use crate::apple::ans_queue::Fault;
use crate::apple::ans_start::{Ended, Phase, Step, Why, TURNS_MAX};
use crate::apple::rtkit_session::SessionError;

/// Send a read that the machine keeps waiting.
fn send(m: &Machine, a: &mut Rig, due: u64) {
    m.hold.set(true);
    let c = a.namespace().unwrap().read(7, buffer(1)).unwrap();
    a.submit(c, due).unwrap();
}

#[test]
fn a_fault_at_any_step_of_the_start_leaves_nothing_mapped() {
    use Break::*;
    // What breaks, what is said, the RTKit buffers and rings kept.
    let cases = [
        (NoWindow, Why::NoDevice, 0, false),
        (ResetHold, Why::Reset, 0, false),
        (ResetRelease, Why::Reset, 0, false),
        (NoHello, Why::Timeout(Step::Rtkit), 0, false),
        // A crashed coprocessor may still reach what it was given.
        (Crash, Why::Rtkit(SessionError::Crashed), 2, false),
        (OwnAddress, Why::Rtkit(SessionError::NoBuffer(1)), 0, false),
        (NoBootStatus, Why::Timeout(Step::BootStatus), 0, false),
        (Enabled, Why::AlreadyEnabled, 0, false),
        (DeadCap, Why::NoDevice, 0, false),
        (DeadStatus, Why::NoDevice, 0, false),
        (ShallowQueue, Why::Capability, 0, false),
        (BigPages, Why::Capability, 0, false),
        (NoNvm, Why::Capability, 0, false),
        // Enabled and never seen ready: it may be on its way up still.
        (NeverReady, Why::Timeout(Step::Ready), 0, true),
        (Fatal, Why::Fatal, 0, true),
        (NoBlocks, Why::Namespace(BadNamespace::Empty), 0, false),
        (Silent(6), Why::Queue(Fault::Timeout(0)), 0, false),
        (Silent(5), Why::Queue(Fault::Timeout(0)), 0, false),
        (Silent(1), Why::Queue(Fault::Timeout(0)), 0, false),
        (Status(6), Why::Command(Step::Identify, 0x4002), 0, false),
        (Status(5), Why::Command(Step::CreateIoCq, 0x4002), 0, false),
        (Status(1), Why::Command(Step::CreateIoSq, 0x4002), 0, false),
        (WrongTag(6), Why::Queue(Fault::NotOut(5)), 0, false),
        (WrongTag(1), Why::Queue(Fault::NotOut(5)), 0, false),
        (Sticky(5), Why::Queue(Fault::Invalidate(0)), 0, false),
    ];
    for (broken, why, kept, rings_kept) in cases {
        for model in [T8103, T8132] {
            let m = Machine::default();
            let mut a = begin(&m, model);
            m.broken.set(Some(broken));
            assert_eq!(settle(&mut a, &mut 0), Phase::Down, "{broken:?}");
            assert_eq!(a.ended(), Some(Ended { why, kept, rings_kept }), "{broken:?}");
            assert_eq!(m.sart_live(), [(0x10_0000, 0x1_0000)], "{broken:?}: only the firmware's");
            let held = a.memory().frames().out.len();
            assert_eq!(held, kept + usize::from(rings_kept), "{broken:?}");
            assert_eq!((a.memory().sart.held(), m.cpu.get()), (0, 0), "{broken:?}");
            assert!(a.namespace().is_none() && a.take_back().is_none());
        }
    }
}

#[test]
fn a_sart_with_no_room_stops_the_start() {
    let m = Machine::default();
    let mut a = begin(&m, T8132);
    m.sart.borrow_mut().extend((0..15).map(|i| (4 * i, 0xff)));
    assert_eq!(settle(&mut a, &mut 0), Phase::Down);
    let why = Why::Rtkit(SessionError::NoBuffer(2));
    assert_eq!(a.ended(), Some(Ended { why, kept: 1, rings_kept: false }));
    assert_eq!((m.sart_live().len(), a.memory().sart.held()), (15, 0));
}

#[test]
fn what_is_not_seen_to_stop_keeps_its_memory() {
    use Break::*;
    // Off counts only of a controller whose firmware then went to sleep.
    for (broken, kept) in [(NeverOff, 0), (NoSleep, 2), (CrashQuiet, 2)] {
        let m = Machine::default();
        let (mut a, mut now) = live(&m, Some(broken));
        send(&m, &mut a, now + 50);
        a.stop(now);
        assert_eq!(settle(&mut a, &mut now), Phase::Down);
        let want = Ended { why: Why::Asked, kept, rings_kept: true };
        assert_eq!(a.ended(), Some(want), "{broken:?}");
        assert_eq!((m.sart_live().len(), a.take_back()), (1, None), "{broken:?}");
    }
}

#[test]
fn a_crash_with_a_read_out_keeps_every_byte_it_could_reach() {
    let m = Machine::default();
    let (mut a, mut now) = live(&m, None);
    send(&m, &mut a, now + 50);
    m.crash();
    let why = Why::Rtkit(SessionError::Crashed);
    assert_eq!(a.poll(now), Err(why));
    assert!(m.finish_one(), "done all the same, in a ring nobody reads now");
    assert_eq!(settle(&mut a, &mut now), Phase::Down);
    assert!(!m.ready.get(), "the controller reads as off");
    assert_eq!(a.ended(), Some(Ended { why, kept: 2, rings_kept: true }));
    assert_eq!((a.take_back(), a.memory().frames().out.len()), (None, 3));
    assert_eq!((m.sart_live().len(), m.cpu.get()), (1, 0));
}

#[test]
fn a_timed_out_read_gives_its_buffer_back_only_once_it_is_down() {
    let m = Machine::default();
    let (mut a, mut now) = live(&m, None);
    send(&m, &mut a, now + 5);
    assert_eq!(a.poll(now + 4), Ok(None));
    assert_eq!(a.poll(now + 5), Err(Why::Queue(Fault::Timeout(2))));
    while a.phase() != Phase::Down {
        assert_eq!(a.take_back(), None, "given back on the way down");
        now += 1;
        a.advance(now);
    }
    assert_eq!((a.take_back(), a.take_back()), (Some(buffer(1)), None));
    assert_eq!(a.memory().frames().out.len(), 0);
}

#[test]
fn a_clock_that_stands_still_ends_every_wait() {
    let m = Machine::default();
    let mut a = begin(&m, T8132);
    m.broken.set(Some(Break::NoHello));
    let turns = (1..).find(|_| a.advance(0) == Phase::Down).unwrap();
    assert!((TURNS_MAX..2 * TURNS_MAX).contains(&turns), "{turns}");
    assert_eq!(a.ended().map(|e| e.why), Some(Why::Timeout(Step::Rtkit)));
}
