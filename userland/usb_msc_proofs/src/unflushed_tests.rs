// NONOS Operating System (AGPL-3.0-or-later)
//! A stick that took writes no flush has put down since, then let go:
//! pulled out, or failing on its port as one plugged straight back does.
//! It lost what its cache held, so it is served no more this boot, and the
//! kernel's next write and flush are answered as no device: a file written
//! before and closed after does not read as saved. One whose writes were
//! flushed is found again as before, and a flush that failed leaves the
//! writes unflushed.

use crate::answers::fails;
use crate::fixture::ready_unit;
use crate::kernel::{flush, write};
use crate::protocol::{E_IO, E_NODEV, OP_BLK_FLUSH};
use crate::scan::report::Stage;
use crate::scan::Medium;
use crate::server::serve::Server;
use crate::serving::{ask, idle, read, until_ready};
use crate::sticks::{held, plug};
use crate::xhci::setup;

/// Steps enough for a stick back on its port to be bound, its port's wait
/// included.
const STEPS: usize = 2_000;

/// The stick out: the controller lists no device, and every call fails.
fn pull() {
    setup(|d| (d.ports.clear(), d.pull_after = Some(0)));
}

/// The stick plugged back, then steps until it is served or `STEPS` pass.
fn plug_back(server: &mut Server) {
    plug(ready_unit(1000));
    for _ in 0..STEPS {
        if matches!(server.scanner.medium, Medium::Ready(_)) {
            return;
        }
        idle(server);
    }
}

#[test]
fn a_stick_pulled_with_writes_not_flushed_is_served_no_more() {
    let mut server = held(1000);
    assert_eq!(write(&mut server), 0);
    pull();
    assert_eq!(read(&mut server), E_NODEV, "the read it was pulled under");
    assert_eq!(server.scanner.report.stage, Stage::Unflushed);
    assert!(matches!(server.scanner.medium, Medium::Changed));
    plug_back(&mut server);
    assert!(matches!(server.scanner.medium, Medium::Changed), "not bound again");
    assert_eq!(write(&mut server), E_NODEV, "no write lands on it");
    assert_eq!(flush(&mut server), E_NODEV, "no flush says it is down");
}

#[test]
fn a_stick_pulled_once_its_writes_were_flushed_is_served_again() {
    let mut server = held(1000);
    assert_eq!(write(&mut server), 0);
    assert_eq!(flush(&mut server), 0);
    pull();
    assert_eq!(read(&mut server), E_NODEV);
    assert_eq!(server.scanner.report.stage, Stage::Gone);
    plug_back(&mut server);
    until_ready(&mut server, 1);
    assert_eq!(write(&mut server), 0, "the stick it held, back on its port");
}

#[test]
fn a_stick_failing_on_its_port_with_writes_not_flushed_is_served_no_more() {
    let mut server = held(1000);
    assert_eq!(write(&mut server), 0);
    // Plugged straight back: still listed on its port, its slot gone.
    setup(|d| d.pull_after = Some(0));
    assert_eq!(read(&mut server), E_IO, "on its port: not said to be gone");
    assert_eq!(server.scanner.report.stage, Stage::Unflushed);
    plug_back(&mut server);
    assert_eq!(write(&mut server), E_NODEV);
}

#[test]
fn a_flush_that_failed_leaves_the_writes_unflushed() {
    let mut server = held(1000);
    assert_eq!(write(&mut server), 0);
    setup(|d| d.answers = fails(0x03, 0x0C).into_iter().collect());
    let failed = ask(&mut server, 0, OP_BLK_FLUSH, &[]).status;
    assert_ne!(failed, 0, "a write error, said");
    pull();
    let _ = read(&mut server);
    for _ in 0..STEPS {
        if !matches!(server.scanner.medium, Medium::Ready(_) | Medium::Checking(_)) {
            break;
        }
        let _ = read(&mut server);
    }
    assert_eq!(server.scanner.report.stage, Stage::Unflushed);
}
