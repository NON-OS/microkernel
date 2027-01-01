// NONOS Operating System (AGPL-3.0-or-later)
//! The SSD stopped and started again, as a sleep and a wake do: it reads the
//! same disk each time and holds no more memory than the first time. After
//! an end that kept memory it is not started again.

use crate::ans_model::{Break, Machine};
use crate::ans_sectors_tests::{image, started, ticks, Disk};
use crate::ans_start_tests::{begin, settle, T8103, T8132};
use crate::apple::ans_queue_types::Fault;
use crate::apple::ans_sectors_types::{ReadError, StartError};
use crate::apple::ans_start::{Phase, Why};
use crate::apple::rtkit_session_types::SessionError;

fn reads(d: &mut Disk, sector: u64) {
    let mut to = vec![0; 20 * 512];
    assert_eq!(d.read(sector, &mut to, ticks()), Ok(()));
    assert!(to == image()[sector as usize * 512..][..to.len()]);
}

#[test]
fn a_disk_stopped_and_started_reads_as_before() {
    let m = Machine::default();
    let mut d = started(&m);
    let held = |d: &Disk| (d.controller().memory().frames().out.len(), m.sart_live().len());
    let first = held(&d);
    for round in 0..9 {
        // An uneven number of completions, so that the ring is left part way.
        (0..=round).for_each(|n| reads(&mut d, 3 + n));
        assert!(d.stop(ticks()), "{round}");
        assert_eq!((held(&d), m.cpu.get()), ((0, 1), 0), "{round}: asleep with nothing held");
        assert_eq!(d.start_again(ticks()), Ok(()), "{round}");
        assert_eq!(held(&d), first, "{round}");
    }
    reads(&mut d, 77);
}

#[test]
fn a_silent_drive_seen_off_can_be_started_again() {
    let m = Machine::default();
    let mut d = started(&m);
    m.hold.set(true);
    let down = ReadError::Down(Why::Queue(Fault::Timeout(2)));
    assert_eq!(d.read(0, &mut [0; 99 * 512], ticks()), Err(down));
    m.hold.set(false);
    assert_eq!(d.start_again(ticks()), Ok(()));
    reads(&mut d, 5);
}

#[test]
fn a_drive_that_may_still_reach_memory_is_not_started_again() {
    for broken in [Break::NeverOff, Break::NoSleep, Break::CrashQuiet] {
        let m = Machine::default();
        let mut d = started(&m);
        m.broken.set(Some(broken));
        assert!(!d.stop(ticks()), "{broken:?}");
        m.broken.set(None);
        m.log.borrow_mut().clear();
        let again = d.start_again(ticks());
        assert_eq!(again, Err(StartError::Down(Why::Asked)), "{broken:?}");
        assert!(m.log.borrow().is_empty() && m.cpu.get() == 0, "{broken:?}: touched");
    }
    let m = Machine::default();
    let mut d = started(&m);
    m.crash();
    let why = Why::Rtkit(SessionError::Crashed);
    assert_eq!(d.idle(ticks()), Err(why));
    assert_eq!(d.start_again(ticks()), Err(StartError::Down(why)));
}

#[test]
fn a_running_drive_or_one_with_no_memory_is_not_started_again() {
    let m = Machine::default();
    let mut d = started(&m);
    assert!(d.start_again(ticks()).is_err());
    reads(&mut d, 0);
    assert!(d.stop(ticks()));
    m.full.set(true);
    assert_eq!(d.start_again(ticks()), Err(StartError::NoMemory));
    m.full.set(false);
    assert_eq!(d.start_again(ticks()), Ok(()));
    reads(&mut d, 1);
}

#[test]
fn the_controller_alone_waits_for_every_read_to_be_taken_back() {
    for chip in [T8103, T8132] {
        let m = Machine::default();
        let (mut a, mut now) = (begin(&m, chip), 0);
        assert!(!a.again(now), "while it starts");
        m.broken.set(Some(Break::Silent(6)));
        assert_eq!(settle(&mut a, &mut now), Phase::Down);
        assert!(!a.again(now), "a command is still out");
        assert!(a.take_back().is_none() && a.clean());
        m.broken.set(None);
        assert!(a.again(now));
        assert_eq!(settle(&mut a, &mut now), Phase::Live);
    }
}

#[test]
fn a_kept_buffer_of_rtkit_alone_holds_it_down() {
    let m = Machine::default();
    m.broken.set(Some(Break::Crash));
    let (mut a, mut now) = (begin(&m, T8132), 0);
    assert_eq!(settle(&mut a, &mut now), Phase::Down);
    assert!(a.ended().is_some_and(|e| e.kept == 2 && !e.rings_kept));
    m.broken.set(None);
    assert!(!a.again(now));
}

#[test]
fn a_second_start_takes_nothing_of_the_first_for_its_own() {
    // Never ready is not off, however ready it was the time before, and a
    // core this start did not wake is not halted by it.
    for (broken, rings_kept) in [(Break::NeverReady, true), (Break::NoWindow, false)] {
        let m = Machine::default();
        let (mut a, mut now) = (begin(&m, T8132), 0);
        assert_eq!(settle(&mut a, &mut now), Phase::Live);
        a.stop(now);
        assert_eq!(settle(&mut a, &mut now), Phase::Down);
        m.broken.set(Some(broken));
        assert!(a.again(now), "{broken:?}");
        assert_eq!(settle(&mut a, &mut now), Phase::Down);
        assert_eq!(a.ended().map(|e| e.rings_kept), Some(rings_kept), "{broken:?}");
    }
}
