// NONOS Operating System (AGPL-3.0-or-later)
//! A block request has one deadline from when it came into the inbox
//! (server/serve.rs): the step it waited behind, its window and every reset
//! in it share it, so it is answered inside the kernel's 35 s wait. One
//! that came too late to be begun is answered `E_BUSY` at once, the device
//! untouched, so the kernel sends it again and a write is made once; a
//! reset with no room left is not begun.

use crate::clock::{advance, at};
use crate::disk::RECOVERY_MS;
use crate::fixture::{frame, one_sector};
use crate::protocol::{E_BUSY, E_TIMEDOUT, OP_BLK_READ, OP_BLK_WRITE};
use crate::scan::Medium;
use crate::server::respond::{sent, Reply};
use crate::server::serve::{Server, REQUEST_DEADLINE_MS, START_FLOOR_MS, STEP_BOUND_MS};
use crate::sticks::bound;
use crate::xhci::{device, setup, Answer};

/// The kernel waits this long for a reply (services/lifecycle/reply_wait.rs).
const KERNEL_WAITS_MS: u64 = 35_000;
const OK: Answer = Answer::Csw { residue: 0, status: 0 };

fn write_body() -> Vec<u8> {
    let mut body = one_sector(7);
    body.extend_from_slice(&[0xAA; 512]);
    body
}

/// The reply to `op` with `body`, queued `late_ms` before now.
fn served(server: &mut Server, op: u16, body: &[u8], late_ms: u64) -> Reply {
    let mut tx = vec![0u8; 64 * 1024];
    if at() < late_ms {
        advance(late_ms);
    }
    let _ = sent();
    server.serve(0, &frame(op, 7, body), &mut tx, at() - late_ms);
    let replies = sent();
    assert_eq!(replies.len(), 1);
    replies[0]
}

const WRITE_10: u8 = 0x2A;

/// The calls driver.xhci0 got, and the WRITEs the device was sent.
fn touched() -> (u32, usize) {
    device(|d| (d.calls, d.commands.iter().filter(|&&op| op == WRITE_10).count()))
}

#[test]
fn a_write_too_late_to_be_begun_is_answered_busy_with_the_device_untouched() {
    let mut server = bound(1000);
    advance(60_000);
    let before = (touched(), at());
    let late = REQUEST_DEADLINE_MS - START_FLOOR_MS + 1;
    let reply = served(&mut server, OP_BLK_WRITE, &write_body(), late);
    assert_eq!(reply.status, E_BUSY);
    assert_eq!((touched(), at()), before, "not one call: the write was not made");
    assert!(matches!(server.scanner.medium, Medium::Ready(_)), "the device kept");
    setup(|d| d.answers = [OK].into_iter().collect());
    let again = served(&mut server, OP_BLK_WRITE, &write_body(), 0);
    assert_eq!(again.status, 0, "sent again, it is made once");
    assert_eq!(touched().1, before.0 .1 + 1, "one WRITE: the write made once");
}

#[test]
fn a_request_begun_with_its_floor_left_is_served() {
    let mut server = bound(1000);
    setup(|d| d.answers = [Answer::Data(vec![0; 512]), OK].into_iter().collect());
    let late = REQUEST_DEADLINE_MS - START_FLOOR_MS;
    assert_eq!(served(&mut server, OP_BLK_READ, &one_sector(7), late).status, 0);
}

/// However long a request waited before it was taken, with a device that
/// stops answering, it is answered by its deadline, inside the kernel's
/// wait, its reset included or left out.
#[test]
fn a_request_is_answered_inside_its_deadline_however_late_it_was_taken() {
    for late in (0..=REQUEST_DEADLINE_MS).step_by(1_000) {
        let mut server = bound(1000);
        setup(|d| d.silent_ms = Some(60_000));
        advance(60_000);
        let start = at();
        let reply = served(&mut server, OP_BLK_WRITE, &write_body(), late);
        let waited = late + (reply.at - start);
        assert!(waited <= REQUEST_DEADLINE_MS, "late {late}: answered {waited} ms after it came");
        assert!(reply.status == E_BUSY || reply.status == E_TIMEDOUT, "{}", reply.status);
    }
}

/// A silent device spends a call's whole wait: the command, then the
/// reset after it, each as long as its window lets it.
#[test]
fn a_reset_with_no_room_left_in_its_request_is_not_begun() {
    let mut server = bound(1000);
    setup(|d| d.silent_ms = Some(60_000));
    advance(60_000);
    let late = REQUEST_DEADLINE_MS - START_FLOOR_MS;
    let start = at();
    let reply = served(&mut server, OP_BLK_READ, &one_sector(7), late);
    assert_eq!(reply.status, E_TIMEDOUT);
    assert_eq!(reply.at - start, START_FLOOR_MS, "12 s left, spent on the command: no reset");
    assert!(matches!(server.scanner.medium, Medium::Checking(_)), "taken up afresh next");
    let mut fresh = bound(1000);
    setup(|d| d.silent_ms = Some(60_000));
    let start = at();
    let reply = served(&mut fresh, OP_BLK_READ, &one_sector(7), 0);
    assert_eq!(reply.status, E_TIMEDOUT);
    assert_eq!(reply.at - start, 18_000 + RECOVERY_MS, "with room for it, the reset is made");
}

/// A device that fails a command after 10 s, with 17 s of the request
/// left: the 7 s after it are less than a reset takes, so none is begun,
/// not one that would be cut off half done.
#[test]
fn a_reset_that_would_be_cut_short_is_not_begun_at_all() {
    let mut server = bound(1000);
    setup(|d| d.silent_ms = Some(10_000));
    advance(60_000);
    let start = at();
    let reply = served(&mut server, OP_BLK_READ, &one_sector(7), REQUEST_DEADLINE_MS - 17_000);
    assert_ne!(reply.status, 0);
    assert_eq!(reply.at - start, 10_000, "the command alone: no reset begun in 7 s");
}

#[test]
fn the_bounds_nest_inside_the_kernels_wait() {
    assert_eq!((REQUEST_DEADLINE_MS, START_FLOOR_MS, STEP_BOUND_MS), (30_000, 12_000, 15_000));
}

const _: () = assert!(STEP_BOUND_MS + START_FLOOR_MS <= REQUEST_DEADLINE_MS);
const _: () = assert!(REQUEST_DEADLINE_MS < KERNEL_WAITS_MS);

/// The server loop, which needs the kernel to run: it reads when each
/// request came, and serves every request queued before the next step, so
/// one queued behind a slow one is not held a step more.
#[test]
fn the_loop_serves_each_request_with_when_it_came_and_all_queued_before_a_step() {
    let at = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_driver_usb_msc/src/server/runner.rs");
    let runner = std::fs::read_to_string(at).expect("runner.rs");
    let call = "ipc_recv_from(SERVICE_INBOX, &mut rx[..], wait, &mut sender, Some(&mut queued));";
    assert!(runner.contains(call));
    assert!(runner.contains("server.serve(sender, &rx[..n as usize], &mut tx, queued);"));
    assert!(runner.contains("const RUN_MAX: usize = 16;"));
    assert!(runner.contains("const AGAIN_LOOK_MS: u64 = 1;"), "a wait of 0 would wait for ever");
    let serve = runner.find("for _ in 0..RUN_MAX").expect("the run of requests");
    assert!(serve < runner.find("server.step();").expect("the step"));
}
