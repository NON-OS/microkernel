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

//! Mail other clients seal to the address of this client names no session,
//! so it goes to the one session that asked with `OP_LISTEN_INBOX` and to no
//! other (NKA-2026-154). Only City may ask; a second session asking is
//! answered `E_BUSY`, the holder closing frees the inbox, and with no holder
//! the mail is dropped.

use crate::destination_tests::{ask, hold, open};
use crate::protocol::{E_BUSY, E_NO_SESSION, E_OK, E_PERM, OP_LISTEN_INBOX};
use crate::server::authz::inbox_reader;
use crate::server::handlers::listen_inbox::handle;
use crate::state::inbox::Inbox;
use crate::state::{INBOX, TABLE};

/// City, registered as app.city.
const A: u32 = 75;
const B: u32 = 76;

fn listen(pid: u32, id: u32) -> u16 {
    ask(pid, OP_LISTEN_INBOX, &id.to_le_bytes(), handle)
}

/// What `route_forward` does with mail that opened under the address key:
/// handed to the holder of the inbox, whose serial it gives; or dropped.
fn mail(body: &[u8]) -> Option<u64> {
    let holder = INBOX.lock().holder()?;
    TABLE.lock().with_serial(holder, |s| s.push(body.to_vec()))?;
    Some(holder)
}

fn backlog(pid: u32, id: u32) -> usize {
    TABLE.lock().with_mut(pid, id, |s| s.backlog().0).unwrap_or(usize::MAX)
}

#[test]
fn unsolicited_mail_goes_only_to_the_inbox_holder_and_a_second_listener_is_busy() {
    let _held = hold();
    nonos_libc::set_service(b"app.city", 5230, A);
    let (a, a2, b) = (open(A), open(A), open(B));
    let sa = TABLE.lock().serial_of(A, a);
    assert_eq!(mail(b"before"), None, "with no holder, mail is dropped");
    assert_eq!(listen(B, b), E_PERM, "a process other than City is refused");
    assert_eq!(listen(A, a), E_OK);
    assert_eq!(listen(A, a), E_OK, "the holder asking again keeps it");
    assert_eq!(listen(A, a2), E_BUSY, "a second session is refused");
    assert_eq!(listen(A, b), E_NO_SESSION, "a session of another pid is not yours");
    assert_eq!(mail(b"hello"), sa);
    assert_eq!((backlog(A, a), backlog(A, a2)), (1, 0), "the holder alone receives it");
    TABLE.lock().close(A, a);
    assert_eq!(INBOX.lock().holder(), None, "the holder closing frees the inbox");
    assert_eq!(mail(b"after"), None, "and mail with no holder is dropped");
    assert_eq!(backlog(A, a2), 0);
    assert_eq!(listen(A, a2), E_OK, "the freed inbox is taken by another session");
    TABLE.lock().close(A, a2);
    TABLE.lock().close(B, b);
    nonos_libc::reset_push();
    assert_eq!(INBOX.lock().holder(), None);
}

#[test]
fn the_inbox_is_held_by_serial_and_freed_by_its_holder_alone() {
    let _held = hold();
    let mut inbox = Inbox::new();
    assert!(inbox.claim(7));
    assert!(!inbox.claim(8), "one holder at a time");
    assert!(!inbox.release(8), "a session that does not hold it frees nothing");
    assert_eq!(inbox.holder(), Some(7));
    assert!(inbox.release(7));
    assert!(inbox.claim(8));
    nonos_libc::set_service(b"app.city", 5230, A);
    assert!(inbox_reader(A) && !inbox_reader(B), "City alone");
    nonos_libc::reset_push();
    assert!(!inbox_reader(A), "no City registered, no reader");
}
