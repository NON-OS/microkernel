// NONOS Operating System (AGPL-3.0-or-later)
//! A coprocessor bring-up against the mailbox model and a model domain:
//! it returns the session once RTKit runs, with its buffers mapped; a crash
//! after buffers were given, a refused message, or a timeout leaves no
//! device address mapped and no memory held; a run whose unmap fails is
//! counted as kept; one that talks is not cut off at the deadline, and one
//! that never stops talking is, after BRING_UP_MESSAGES.

use crate::apple::coproc_memory::CoprocMemory;
use crate::apple::mtp_bring_up::*;
use crate::apple::rtkit::ep;
use crate::apple::rtkit_session::{Session, SessionError};
use crate::asc_mailbox_tests::Model;
use crate::coproc_memory_tests::{Frames, Space, WINDOW};

fn mgmt(kind: u64, low: u64) -> (u64, u64) {
    ((kind << 52) | low, 0)
}

/// HELLO, one map page with the crash log and syslog, then IOP power ON.
fn handshake(model: &Model) {
    let map = (1 << 51) | (1 << ep::CRASHLOG) | (1 << ep::SYSLOG);
    for w in [mgmt(1, (12 << 16) | 11), mgmt(8, map), mgmt(7, 0x20)] {
        model.to_ap.borrow_mut().push_back(w);
    }
}

fn request(endpoint: u8, pages: u64) -> (u64, u64) {
    ((1 << 52) | (pages << 44), u64::from(endpoint))
}

fn memory() -> CoprocMemory<Space, Frames> {
    CoprocMemory::new(Space::default(), Frames::default(), WINDOW).unwrap()
}

type Memory = CoprocMemory<Space, Frames>;

/// Woken at time 0 and stepped once at each of `times`; the session if it
/// came up, None while it is still waking.
fn bring_up<'a>(
    model: &'a Model,
    m: &mut Memory,
    times: impl IntoIterator<Item = u64>,
) -> Result<Option<Session<&'a Model>>, Failed> {
    let mut waking = BringUp::wake(model, 0);
    for now in times {
        waking = match waking.step(m, now)? {
            Came::Waking(waking) => waking,
            Came::Up(session) => return Ok(Some(session)),
        };
    }
    Ok(None)
}

#[test]
fn a_coprocessor_that_runs_keeps_its_buffers_mapped() {
    let (model, mut m) = (Model::new(16), memory());
    handshake(&model);
    model.to_ap.borrow_mut().push_back(request(ep::SYSLOG, 2));
    model.to_ap.borrow_mut().push_back(mgmt(0xb, 0x20));
    let s = bring_up(&model, &mut m, [0]).unwrap().expect("up in one step");
    assert!(s.running());
    assert_eq!(m.space.maps.len(), 1);
}

#[test]
fn what_it_says_once_running_is_left_for_its_driver() {
    let (model, mut m) = (Model::new(16), memory());
    handshake(&model);
    model.to_ap.borrow_mut().push_back(mgmt(0xb, 0x20));
    model.to_ap.borrow_mut().push_back((7, 0x20));
    assert!(bring_up(&model, &mut m, [0]).unwrap().is_some());
    assert_eq!(model.to_ap.borrow().len(), 1);
}

#[test]
fn a_silent_coprocessor_is_waited_for_until_the_deadline_and_no_longer() {
    let (model, mut m) = (Model::new(16), memory());
    assert!(bring_up(&model, &mut m, [0, 1, BRING_UP_NS - 1]).unwrap().is_none());
    let r = bring_up(&model, &mut m, [BRING_UP_NS]);
    assert_eq!(r.err(), Some(Failed { why: BringUpError::Timeout, kept: 0 }));
}

#[test]
fn a_step_that_came_late_still_takes_the_answer() {
    let (model, mut m) = (Model::new(16), memory());
    handshake(&model);
    model.to_ap.borrow_mut().push_back(mgmt(0xb, 0x20));
    assert!(bring_up(&model, &mut m, [BRING_UP_NS * 9]).unwrap().is_some());
}

#[test]
fn one_that_never_stops_talking_ends_after_its_messages() {
    let (model, mut m) = (Model::new(8192), memory());
    handshake(&model);
    // Syslog entries, before both power states read ON.
    let entry = (5 << 52, u64::from(ep::SYSLOG));
    model.to_ap.borrow_mut().extend(vec![entry; 4096]);
    let steps = std::cell::Cell::new(0u32);
    let late = std::iter::repeat(BRING_UP_NS).inspect(|_| steps.set(steps.get() + 1));
    let r = bring_up(&model, &mut m, late);
    assert_eq!(r.err().map(|f| f.why), Some(BringUpError::Timeout));
    assert_eq!(steps.get(), BRING_UP_MESSAGES / MESSAGES_MAX);
}

#[test]
fn a_crash_mid_bring_up_leaves_no_device_address_mapped() {
    let (model, mut m) = (Model::new(16), memory());
    handshake(&model);
    model.to_ap.borrow_mut().push_back(request(ep::SYSLOG, 2));
    model.to_ap.borrow_mut().push_back(request(ep::CRASHLOG, 1));
    // The crash log asking again: RTKit crashed.
    model.to_ap.borrow_mut().push_back(request(ep::CRASHLOG, 1));
    let r = bring_up(&model, &mut m, [0]);
    assert_eq!(
        r.err(),
        Some(Failed { why: BringUpError::Session(SessionError::Crashed), kept: 0 })
    );
    assert!(m.space.maps.is_empty(), "no IOVA left mapped");
    assert!(m.frames.out.is_empty(), "no memory held");
}

#[test]
fn a_timeout_tears_down_and_an_unmap_that_fails_is_counted() {
    for stuck in [false, true] {
        let (model, mut m) = (Model::new(16), memory());
        handshake(&model);
        model.to_ap.borrow_mut().push_back(request(ep::SYSLOG, 1));
        m.space.stuck = stuck;
        let r = bring_up(&model, &mut m, [0, BRING_UP_NS]);
        let kept = usize::from(stuck);
        assert_eq!(r.err(), Some(Failed { why: BringUpError::Timeout, kept }));
        assert_eq!(m.space.maps.is_empty(), !stuck);
        assert_eq!(m.frames.out.len(), kept, "a run still mapped keeps its memory");
    }
}
