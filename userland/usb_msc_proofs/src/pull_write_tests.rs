// NONOS Operating System (AGPL-3.0-or-later)
//! A stick pulled out part way through a write, at each transfer of it: the
//! command block, the data and the status. The write is answered as no
//! device at once, so the store writer can say the disk went away; the stick is
//! let go with its slot given back once, each request is asked again until
//! it is gone and then refused as no device, no step holds the server past
//! its bound, and the same stick plugged back in is served once more. A
//! write that fails with the stick on its port is an I/O error, as before.

use crate::fixture::ready_unit;
use crate::kernel::write;
use crate::protocol::{E_AGAIN, E_IO, E_NODEV};
use crate::scan::report::Stage;
use crate::scan::Medium;
use crate::server::serve::Server;
use crate::serving::{idle, read, until_ready};
use crate::sticks::{held, plug};
use crate::xhci::{device, setup};

/// The calls a write of one sector makes: command block, data, status.
const WRITE_CALLS: u32 = 3;
/// The steps a pulled stick may take to be let go.
const LET_GO_STEPS: usize = 2_000;

/// A write, with the stick out once it has answered `calls` more calls.
fn write_pulled_after(server: &mut Server, calls: u32) -> i32 {
    setup(|d| (d.ports.clear(), d.pull_after = Some(calls)));
    let mut body = crate::fixture::one_sector(7);
    body.extend_from_slice(&[0xAA; 512]);
    crate::serving::ask(server, 0, crate::protocol::OP_BLK_WRITE, &body).status
}

#[test]
fn a_stick_pulled_at_each_transfer_of_a_write_fails_it_and_is_let_go() {
    for calls in 0..WRITE_CALLS {
        let mut server = held(1000);
        let status = write_pulled_after(&mut server, calls);
        assert_eq!(status, E_NODEV, "pulled at {calls}: the cut write, answered no device");
        assert_eq!(server.scanner.report.stage, Stage::Gone, "pulled at {calls}: checked at once");
        for step in 0.. {
            if matches!(server.scanner.medium, Medium::Absent) {
                break;
            }
            assert!(
                step < LET_GO_STEPS,
                "pulled at {calls}: not let go: {:?}",
                server.scanner.report
            );
            let w = write(&mut server);
            assert!(matches!(w, E_AGAIN | E_NODEV), "pulled at {calls}: no write lands: {w}");
            idle(&mut server);
        }
        assert_eq!(device(|d| d.disabled.clone()), vec![1], "pulled at {calls}: its slot, once");
        for _ in 0..10 {
            assert_eq!(write(&mut server), E_NODEV, "pulled at {calls}: no write lands");
            assert_eq!(read(&mut server), E_NODEV, "pulled at {calls}");
        }
    }
}

#[test]
fn the_same_stick_plugged_back_after_a_pulled_write_is_served_again() {
    let mut server = held(1000);
    assert_ne!(write_pulled_after(&mut server, 1), 0);
    for step in 0.. {
        if matches!(server.scanner.medium, Medium::Absent) {
            break;
        }
        assert!(step < LET_GO_STEPS, "not let go: {:?}", server.scanner.report);
        idle(&mut server);
    }
    plug(ready_unit(1000));
    until_ready(&mut server, 2_000);
    assert_eq!(write(&mut server), 0, "the stick it held, back on its port");
}

#[test]
fn a_held_stick_that_fails_a_write_on_its_port_is_an_io_error() {
    let mut server = held(1000);
    setup(|d| d.pull_after = Some(1));
    let mut body = crate::fixture::one_sector(7);
    body.extend_from_slice(&[0xAA; 512]);
    let status = crate::serving::ask(&mut server, 0, crate::protocol::OP_BLK_WRITE, &body).status;
    assert_eq!(status, E_IO, "still listed on its port: not said to be gone");
}
