// NONOS Operating System (AGPL-3.0-or-later)
//! What the SSD driver keeps to when a step goes wrong: it is off after a
//! read that stalled, a clock that stands still cuts no later step short, an
//! end of one run says nothing of the next, and it writes its own memory alone.

use crate::ans_model::{Break, Machine};
use crate::ans_sectors_tests::{image, started, ticks};
use crate::ans_start_tests::{begin, live, settle, T8132};
use crate::apple::ans_queue::RINGS_BYTES;
use crate::apple::ans_sectors_types::{ReadError, MEMORY_BYTES};
use crate::apple::ans_start::{Ended, Phase, Step, Why, TURNS_MAX};

#[test]
fn a_read_that_stalled_leaves_the_drive_off() {
    let m = Machine::default();
    let mut d = started(&m);
    m.hold.set(true);
    assert_eq!(d.read(0, &mut [0; 512], || 99), Err(ReadError::Stalled));
    assert_eq!((m.ready.get(), m.cpu.get(), d.sectors()), (false, 0, None));
    assert!(d.controller().memory().frames().out.is_empty());
}

#[test]
fn every_read_lands_in_the_memory_taken_for_reads() {
    let m = Machine::default();
    let mut d = started(&m);
    let mut to = vec![0; 99 * 512];
    assert_eq!(d.read(3, &mut to, ticks()), Ok(()));
    assert!(to == image()[3 * 512..][..to.len()]);
    // Beside the rings and the memory of the reads it holds the two buffers
    // of RTKit, which are the coprocessor's to write.
    let held = d.controller().memory().frames().out.clone();
    let ours = |len: u64| len == RINGS_BYTES || len == MEMORY_BYTES;
    assert_eq!((held.len(), held.values().filter(|&&len| ours(len)).count()), (4, 2));
    for page in m.mem.borrow().keys().map(|n| n * 4096) {
        let inside = |(&pa, &len): (&u64, &u64)| ours(len) && (pa..pa + len).contains(&page);
        assert!(held.iter().any(inside), "{page:#x} is not for the reads");
    }
}

#[test]
fn a_clock_that_stands_still_gives_each_step_its_own_turns() {
    let m = Machine::default();
    let mut a = begin(&m, T8132);
    m.broken.set(Some(Break::NoBootStatus));
    while matches!(a.advance(0), Phase::Up(_)) {}
    m.broken.set(Some(Break::NoSleep));
    let turns = (0..2 * TURNS_MAX).position(|_| a.advance(0) == Phase::Down);
    assert!(turns.is_some_and(|n| n >= TURNS_MAX as usize), "{turns:?} turns to fall asleep in");
}

#[test]
fn a_start_says_nothing_of_how_the_run_before_it_ended() {
    let m = Machine::default();
    let (mut a, mut now) = (begin(&m, T8132), 0);
    m.broken.set(Some(Break::NoBootStatus));
    assert_eq!(settle(&mut a, &mut now), Phase::Down);
    assert_eq!(a.poll(now), Err(Why::Timeout(Step::BootStatus)));
    m.broken.set(None);
    assert!(a.again(now));
    assert_eq!(a.poll(now), Err(Why::Asked));
}

#[test]
fn a_controller_that_failed_before_it_was_ready_is_not_taken_for_off() {
    for second in [false, true] {
        let m = Machine::default();
        let (mut a, mut now) = (begin(&m, T8132), 0);
        if second {
            (a, now) = live(&m, None);
            a.stop(now);
            assert_eq!(settle(&mut a, &mut now), Phase::Down);
            assert!(a.again(now));
        }
        m.broken.set(Some(Break::Fatal));
        while matches!(a.phase(), Phase::Up(_)) {
            now += 1;
            a.advance(now);
        }
        // From here CSTS reads 0, as it does on the way up too.
        m.broken.set(None);
        assert_eq!(settle(&mut a, &mut now), Phase::Down);
        let ended = Ended { why: Why::Fatal, kept: 0, rings_kept: true };
        assert_eq!(a.ended(), Some(ended), "second: {second}");
    }
}

#[test]
fn a_controller_ready_too_late_is_still_seen_to_go_off() {
    let m = Machine::default();
    let (mut a, mut now) = (begin(&m, T8132), 0);
    m.broken.set(Some(Break::NeverReady));
    while matches!(a.phase(), Phase::Up(_)) {
        now += 1;
        a.advance(now);
    }
    m.broken.set(Some(Break::NeverOff));
    m.ready.set(true);
    a.advance(now);
    m.broken.set(None);
    m.ready.set(false);
    assert_eq!(settle(&mut a, &mut now), Phase::Down);
    let why = Why::Timeout(Step::Ready);
    assert_eq!(a.ended(), Some(Ended { why, kept: 0, rings_kept: false }));
}
