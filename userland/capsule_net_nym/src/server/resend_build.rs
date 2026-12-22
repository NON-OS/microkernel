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

//! A resend built and sent: everything due for the recipient of a session
//! sealed again on a fresh route while the table is held, then queued once
//! it is released, each fragment a job of its own.

use alloc::vec::Vec;

use super::{recipient_of, LEDGER};
use crate::ack::ledger::{next_wait_ms, Resend, LEDGER_RECIPIENT};
use crate::mixnet::{encode_fragment, Addressed};
use crate::server::handlers::ready;
use crate::state::{Gateway, Session};
use crate::trace;

/// A resend sealed and ready, with what its record needs once it has left.
pub(super) struct Ready {
    resend: Resend,
    packet: Vec<u8>,
    wait_ms: i64,
}

pub(super) type Built = Option<(Gateway, [u8; LEDGER_RECIPIENT], Vec<Ready>)>;

/// Seal everything due for the recipient of this session. Built while the table
/// is held and sent once it is released, as a top up is.
pub(super) fn build(session: &Session, now: i64, live: &[[u8; LEDGER_RECIPIENT]]) -> Built {
    let recipient = recipient_of(session);
    let mut due = Vec::new();
    let swept = LEDGER.lock().due(now, live, Some(&recipient), &mut due);
    if swept.given_up != 0 {
        trace::say_num(b"resend: fragments out of tries, given up", swept.given_up as u64);
    }
    if due.is_empty() {
        return None;
    }
    let Ok(prepared) = ready(session, 0) else {
        // Nothing can be sealed now; the fragments stay out of the ledger,
        // and the stream they belonged to ends on its own silence.
        trace::say_num(b"resend: could not prepare, fragments let go", due.len() as u64);
        return None;
    };
    let (mut identity, mut encryption, mut gateway) = ([0u8; 32], [0u8; 32], [0u8; 32]);
    identity.copy_from_slice(&recipient[..32]);
    encryption.copy_from_slice(&recipient[32..64]);
    gateway.copy_from_slice(&recipient[64..]);
    let addressed = Addressed {
        destination: &identity,
        destination_encryption: &encryption,
        destination_gateway: &gateway,
        our_identity: &prepared.identity,
        ack_key: &prepared.ack_key,
        home: &prepared.home,
        sender_tag: &session.sender_tag,
        reply_surbs: &[],
    };
    let mut out = Vec::with_capacity(due.len());
    for resend in due {
        let Some((packet, fresh_ms)) =
            encode_fragment(&addressed, resend.frag_id, &resend.fragment)
        else {
            continue;
        };
        let wait_ms = next_wait_ms(resend.wait_ms).max(fresh_ms);
        out.push(Ready { resend, packet, wait_ms });
    }
    Some((session.gateway, recipient, out))
}

pub(super) fn send(recipient: &[u8; LEDGER_RECIPIENT], packets: Vec<Ready>) {
    let total = packets.len();
    let mut queued = 0usize;
    // Each fragment is its own job: it is recorded again when it leaves, and
    // a full queue keeps the rest for the next turn of the ledger.
    for r in packets {
        let done = crate::server::Done::Resent {
            recipient: *recipient,
            resend: r.resend,
            wait_ms: r.wait_ms,
        };
        if crate::server::enqueue(None, alloc::vec![crate::server::Frame::Sphinx(r.packet)], done)
            != crate::protocol::E_OK
        {
            break;
        }
        queued += 1;
    }
    trace::say_two(b"resend: fragments queued again, of due", queued as u64, total as u64);
}
