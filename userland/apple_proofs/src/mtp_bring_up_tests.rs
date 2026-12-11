// NONOS Operating System (AGPL-3.0-or-later)
//! A coprocessor bring-up against the mailbox model and a model domain:
//! it returns the session once RTKit runs, with its buffers mapped; a crash
//! after buffers were given, a refused message, or a timeout leaves no
//! device address mapped and no memory held; a run whose unmap fails is
//! counted as kept; and the wait ends by the deadline or POLLS_MAX.

use crate::apple::coproc_memory::CoprocMemory;
use crate::apple::mtp_bring_up::{bring_up, BringUpError, Failed};
use crate::apple::rtkit::ep;
use crate::apple::rtkit_session::SessionError;
use crate::asc_mailbox_tests::Model;
use crate::coproc_memory_tests::{Frames, Space, WINDOW};
use std::cell::Cell;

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

#[test]
fn a_coprocessor_that_runs_keeps_its_buffers_mapped() {
    let (model, mut m) = (Model::new(16), memory());
    handshake(&model);
    model.to_ap.borrow_mut().push_back(request(ep::SYSLOG, 2));
    model.to_ap.borrow_mut().push_back(mgmt(0xb, 0x20));
    let s = bring_up(&model, &mut m, || false).unwrap();
    assert!(s.running());
    assert_eq!(m.space.maps.len(), 1);
}

#[test]
fn a_crash_mid_bring_up_leaves_no_device_address_mapped() {
    let (model, mut m) = (Model::new(16), memory());
    handshake(&model);
    model.to_ap.borrow_mut().push_back(request(ep::SYSLOG, 2));
    model.to_ap.borrow_mut().push_back(request(ep::CRASHLOG, 1));
    // The crash log asking again: RTKit crashed.
    model.to_ap.borrow_mut().push_back(request(ep::CRASHLOG, 1));
    let r = bring_up(&model, &mut m, || false);
    assert_eq!(
        r.err(),
        Some(Failed { why: BringUpError::Session(SessionError::Crashed), kept: 0 })
    );
    assert!(m.space.maps.is_empty(), "no IOVA left mapped");
    assert!(m.frames.out.is_empty(), "no memory held");
}

#[test]
fn a_timeout_tears_down_and_an_unmap_that_fails_is_counted() {
    let (model, mut m) = (Model::new(16), memory());
    handshake(&model);
    model.to_ap.borrow_mut().push_back(request(ep::SYSLOG, 1));
    let polls = Cell::new(0);
    let r = bring_up(&model, &mut m, || {
        polls.set(polls.get() + 1);
        polls.get() > 8
    });
    assert_eq!(r.err(), Some(Failed { why: BringUpError::Timeout, kept: 0 }));
    assert!(m.space.maps.is_empty() && m.frames.out.is_empty());
    let (model, mut m) = (Model::new(16), memory());
    handshake(&model);
    model.to_ap.borrow_mut().push_back(request(ep::SYSLOG, 1));
    m.space.stuck = true;
    let r = bring_up(&model, &mut m, || false);
    assert_eq!(
        r.err().map(|f| (f.why, f.kept)),
        Some((BringUpError::Timeout, 1)),
        "POLLS_MAX ends it"
    );
    assert_eq!(m.frames.out.len(), 1, "a run still mapped keeps its memory");
}
