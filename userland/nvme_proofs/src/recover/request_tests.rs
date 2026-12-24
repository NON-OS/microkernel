// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! A request on the driver's queue, as the server serves it: a failure
//! worth it is sent again, the reply carries the controller's own status,
//! and a controller gone or a reset failed takes the queue with it, so
//! every later request is refused without touching the device. A drive
//! pulled out mid-request is answered no device at once, in plain words,
//! not after the whole wait.

use nonos_libc::logged;

use super::server::Server;
use crate::fake::{register, up};
use crate::nvm::sq_tail_doorbell;
use crate::protocol::{device_status, E_NODEV, E_TIMEDOUT};

#[test]
fn a_transient_failure_is_sent_again_and_the_reply_is_ok() {
    let mut s = Server::new(up());
    s.fake.borrow_mut().fail = vec![(1, 0x06 << 1)]; // Internal Error
    let r = s.read(None);
    assert_eq!((r.status, r.sent), (Ok(()), 2));
}

#[test]
fn a_failure_not_worth_retrying_answers_with_the_controllers_status() {
    let mut s = Server::new(up());
    // Unrecovered Read Error (SCT 2, SC 81h), then Invalid Field with DNR.
    s.fake.borrow_mut().fail = vec![(1, (2 << 9) | (0x81 << 1)), (2, 0x8000 | (0x02 << 1))];
    let (media, refused) = (s.read(None), s.read(None));
    assert_eq!((media.status, media.sent), (Err(device_status(2, 0x81)), 1));
    assert_eq!((refused.status, refused.sent), (Err(device_status(0, 0x02)), 2));
    assert!(s.io.as_ref().is_some_and(|io| io.stuck().is_none()), "nothing left out");
}

#[test]
fn a_controller_gone_or_a_reset_failed_takes_the_queue_with_it() {
    for (gone, words) in [(true, "gone from the bus"), (false, "reset failed")] {
        let mut s = Server::new(up());
        s.fake.borrow_mut().stall.push(1);
        (s.fake.borrow_mut().gone, s.fake.borrow_mut().wedged) = (gone, !gone);
        let timed_out = s.read(None);
        let want = if gone { E_NODEV } else { E_TIMEDOUT };
        assert_eq!(timed_out.status, Err(want), "the request in flight");
        assert!(s.io.is_none(), "{words}: the queue is dropped");
        assert!(logged().last().is_some_and(|l| l.contains(words)), "{:?}", logged().last());
        let from = s.fake.borrow().admin_seen.len();
        let sent = register(s.device.regs, sq_tail_doorbell(1, 0));
        let next = s.read(None);
        assert_eq!((next.status, next.ms), (Err(E_NODEV), 0), "refused at once");
        assert_eq!((s.ops_since(from).len(), next.sent), (0, sent), "the device left alone");
    }
}

#[test]
fn a_drive_pulled_mid_request_is_answered_at_once_and_said_plainly() {
    let mut s = Server::new(up());
    s.fake.borrow_mut().stall.push(1);
    s.fake.borrow_mut().gone = true;
    let from = logged().len();
    let r = s.read(None);
    assert_eq!(r.status, Err(E_NODEV));
    // A few reads of the fake clock (100 ms each), not the 30 s bound.
    assert!(r.ms < 1_000, "waited {} ms for a drive that is gone", r.ms);
    let said = &logged()[from..];
    let plain = "the disk is gone (pulled out or without power); reads and writes of its files";
    assert!(said.iter().any(|l| l.contains(plain)), "{said:?}");
    assert!(!said.iter().any(|l| l.contains("did not answer in time")), "{said:?}");
    assert!(s.io.is_none(), "the queue goes with the drive");
}

#[test]
fn a_drive_still_there_but_slow_waits_its_bound_as_before() {
    let mut s = Server::new(up());
    s.fake.borrow_mut().stall.push(1);
    s.fake.borrow_mut().wedged = true;
    let r = s.read(None);
    assert_eq!(r.status, Err(E_TIMEDOUT));
    assert!(r.ms >= 1_000, "gave up after {} ms on a drive that answers CSTS", r.ms);
}

#[test]
fn a_namespace_deleted_under_the_queue_is_said_once_and_refused_from_then_on() {
    let mut s = Server::new(up());
    // Invalid Namespace or Format, Do Not Retry.
    s.fake.borrow_mut().fail = vec![(1, 0x8000 | (0x0b << 1))];
    let from = logged().len();
    let r = s.read(None);
    assert_eq!((r.status, r.sent), (Err(E_NODEV), 1));
    let said: Vec<_> =
        logged()[from..].iter().filter(|l| l.contains("is gone from the disk")).cloned().collect();
    assert_eq!(said.len(), 1, "{:?}", &logged()[from..]);
    assert!(said[0].contains("namespace 1 ") && said[0].contains("reads and writes of its files"));
    assert!(s.io.is_none(), "the queue goes with the namespace");
    let seen = s.fake.borrow().admin_seen.len();
    let next = s.read(None);
    assert_eq!((next.status, next.ms), (Err(E_NODEV), 0), "refused at once");
    assert_eq!(s.ops_since(seen).len(), 0, "the device left alone");
}

#[test]
fn a_namespace_not_ready_is_sent_again_and_keeps_its_queue() {
    let mut s = Server::new(up());
    // Namespace Not Ready (82h), DNR clear: transient, sent again.
    s.fake.borrow_mut().fail = vec![(1, 0x82 << 1)];
    let r = s.read(None);
    assert_eq!((r.status, r.sent), (Ok(()), 2));
    assert!(s.io.is_some());
}
