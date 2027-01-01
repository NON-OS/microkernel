// NONOS Operating System (AGPL-3.0-or-later)
//! What goes wrong under a read in sectors: a bad block fails its read and no
//! other, a drive that lies leaves no old bytes, and a drive that falls
//! silent or crashes is taken down in bounded time with no memory given back
//! that it could still reach.

use crate::ans_model::{Break, Machine};
use crate::ans_sectors_tests::{image, started, ticks};
use crate::ans_start_tests::{begin, T8132};
use crate::apple::ans_namespace::BadNamespace;
use crate::apple::ans_queue_types::Fault;
use crate::apple::ans_sectors::Sectors;
use crate::apple::ans_sectors_types::{ReadError, StartError, READ_MS, SLOTS};
use crate::apple::ans_start::{Why, TURNS_MAX};
use crate::apple::rtkit_session_types::SessionError;

#[test]
fn a_bad_block_fails_its_read_and_no_other() {
    let m = Machine::default();
    let mut d = started(&m);
    m.bad.set(Some((40, 0x4281)));
    for sectors in [1, 8, 400] {
        m.log.borrow_mut().clear();
        let r = d.read(40 * 8, &mut vec![0; sectors * 512], ticks());
        assert_eq!(r, Err(ReadError::Media(0x4281)), "{sectors}");
        let sent = m.log.borrow().iter().filter(|w| w.0 == 0x24910).count();
        assert!(sent <= SLOTS, "{sent} sent, some after the failure");
        assert!(m.tcbs.borrow().is_empty(), "a read left out");
    }
    let mut to = vec![0; 400 * 512];
    assert_eq!(d.read(41 * 8, &mut to, ticks()), Ok(()));
    assert!(to == image()[41 * 4096..][..to.len()]);
}

#[test]
fn a_drive_that_wrote_nothing_gives_zeros() {
    let m = Machine::default();
    let mut d = started(&m);
    let mut to = vec![0xee; 8192];
    assert_eq!(d.read(0, &mut to, ticks()), Ok(()));
    m.lie.set(Some(9));
    assert_eq!(d.read(9 * 8, &mut to, ticks()), Ok(()));
    assert!(to.iter().all(|&b| b == 0), "the bytes of an earlier read");
}

#[test]
fn a_silent_drive_is_taken_down_in_time() {
    let m = Machine::default();
    let mut d = started(&m);
    m.hold.set(true);
    let mut now = 0;
    let mut clock = || {
        now += 1;
        now
    };
    let down = Err(ReadError::Down(Why::Queue(Fault::Timeout(2))));
    assert_eq!(d.read(0, &mut vec![0; 99 * 512], &mut clock), down);
    assert!((READ_MS..READ_MS + 200).contains(&now), "{now}");
    assert_eq!(d.controller().memory().frames().out.len(), 0, "seen off, so all of it is back");
    assert_eq!(d.read(0, &mut [0; 512], ticks()), down, "and it stays down");
}

#[test]
fn memory_a_drive_may_still_reach_is_kept() {
    for broken in [Break::NeverOff, Break::NoSleep] {
        let m = Machine::default();
        let mut d = started(&m);
        m.broken.set(Some(broken));
        m.hold.set(true);
        assert!(d.read(0, &mut [0; 512], ticks()).is_err());
        let out = &d.controller().memory().frames().out;
        assert!(out.values().any(|&len| len == 0x1_0000), "{broken:?}: given back");
        assert!(!d.stop(ticks()), "{broken:?}");
    }
}

#[test]
fn a_crash_is_said_by_a_read_and_while_idle() {
    let down = Why::Rtkit(SessionError::Crashed);
    let m = Machine::default();
    let mut d = started(&m);
    assert_eq!(d.idle(ticks()), Ok(()));
    m.crash();
    assert_eq!(d.idle(ticks()), Err(down));
    assert_eq!(d.sectors(), None);
    let m = Machine::default();
    let mut d = started(&m);
    m.hold.set(true);
    m.crash();
    assert_eq!(d.read(0, &mut [0; 512], ticks()), Err(ReadError::Down(down)));
}

#[test]
fn a_clock_that_stands_still_ends_a_read() {
    let m = Machine::default();
    let mut d = started(&m);
    m.hold.set(true);
    let mut turns = 0;
    let clock = || {
        turns += 1;
        99
    };
    assert_eq!(d.read(0, &mut [0; 512], clock), Err(ReadError::Stalled));
    assert!((TURNS_MAX..TURNS_MAX + 99).contains(&turns), "{turns}");
}

#[test]
fn a_start_that_fails_leaves_nothing() {
    let m = Machine::default();
    let mut d = Sectors::new(begin(&m, T8132));
    m.broken.set(Some(Break::NoBlocks));
    let why = Why::Namespace(BadNamespace::Empty);
    assert_eq!(d.start(ticks()), Err(StartError::Down(why)));
    assert_eq!(d.controller().memory().frames().out.len(), 0);

    let m = Machine::default();
    let mut d = Sectors::new(begin(&m, T8132));
    let mut now = 0;
    let clock = || {
        now += 1;
        // The controller is up by the time there is no memory left.
        m.full.set(m.ready.get());
        now
    };
    assert_eq!(d.start(clock), Err(StartError::NoMemory));
    assert_eq!((m.ready.get(), d.controller().memory().frames().out.len()), (false, 0));
}
