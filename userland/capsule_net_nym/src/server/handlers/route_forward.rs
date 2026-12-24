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
//! A message another client sealed to the address of this client: opened with
//! the encryption key of the address, its acknowledgement sent on so the sender
//! stops sending it again, its fragments rebuilt, and its data handed to
//! the one session listening for such mail (`OP_LISTEN_INBOX`). It came on
//! no reply block, so it names no session; with no listener it is dropped.

use alloc::vec;

use nonos_libc::mk_uptime_ms;

use crate::message::data_of;
use crate::mixnet::frame_mix_packet;
use crate::payload::{open_payload, Unopened};
use crate::reply::{Collected, FORWARDED};
use crate::server::{enqueue, Done, Frame};
use crate::state::{client_encryption, INBOX};
use crate::trace;

/// The padded first-hop address an acknowledgement starts with.
const ACK_ADDRESS: usize = crate::ack::PADDED_ADDRESS_BYTES;

/// Takes `payload` if it was sealed to this client; false when it was not.
pub fn route_forward(payload: &[u8]) -> bool {
    let key = match client_encryption() {
        Ok(key) => key,
        Err(why) => {
            trace::say(why.as_bytes());
            return false;
        }
    };
    // A payload too short, or whose agreement fails, was not sealed to this
    // client; one whose key cannot be derived is the fault of this client.
    let opened = match open_payload(payload, &key.secret) {
        Ok(opened) => opened,
        Err(Unopened::Derive) => {
            trace::say(b"a forward payload's key could not be derived");
            return false;
        }
        Err(Unopened::Short | Unopened::Agreement) => return false,
    };
    // Sealed to this client, but nobody listens: dropped, unanswered.
    let Some(owner) = INBOX.lock().holder() else {
        trace::say(b"push dropped: mail for this address, and no session listens");
        return true;
    };
    // A fragment is acknowledged only once its message can reach the
    // reader: acknowledged, then dropped from a full queue, the sender never
    // sent it again. Not taken, unacknowledged, it is sent again later.
    if !super::deliver::has_room(owner) {
        trace::say(b"push held back: the listening session's queue is full; sent again later");
        return true;
    }
    let mut pending = FORWARDED.lock();
    let message = match pending.collect(owner, &opened.fragment, mk_uptime_ms()) {
        Collected::Complete(message) => message,
        Collected::Held | Collected::Duplicate => {
            drop(pending);
            send_ack(&opened.ack);
            return true;
        }
        // Not a fragment once opened: sealed to someone else, or to no one.
        Collected::Refused => return false,
    };
    drop(pending);
    send_ack(&opened.ack);
    match data_of(&message) {
        Some(data) => {
            trace::say_num(b"message for this address, bytes", data.len() as u64);
            super::deliver::deliver(owner, data);
        }
        None => {
            trace::say_num(b"message for this address carried no data, bytes", message.len() as u64)
        }
    }
    true
}

/// Sends the acknowledgement on to its first hop, as the sender asked.
fn send_ack(ack: &[u8]) {
    if ack.len() <= ACK_ADDRESS {
        return;
    }
    let mut first_hop = [0u8; 32];
    first_hop[..ACK_ADDRESS].copy_from_slice(&ack[..ACK_ADDRESS]);
    let frame = frame_mix_packet(&first_hop, &ack[ACK_ADDRESS..]);
    if enqueue(None, vec![Frame::Sphinx(frame)], Done::Nothing) != crate::protocol::E_OK {
        trace::say(b"acknowledgement dropped: the send queue is full");
    }
}
