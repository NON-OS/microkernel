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

//! `build` and `send` for a top up: the packets carrying new reply blocks,
//! built while the session table is held and sent once it is released.

use alloc::vec::Vec;

use crate::message::repliable_additional_surbs;
use crate::mixnet::{encode_built, Addressed, Encoded};
use crate::protocol::E_OK;
use crate::reply::RECIPIENT_BYTES;
use crate::server::{Done, Frame};
use crate::state::{Gateway, Session};
use crate::surb::build_supply;
use crate::trace;

use super::send_ready::ready;

/// The packets carrying `count` new reply blocks to `recipient`.
///
/// Built while the table is held and sent once it is released. Sending
/// reaches for the table again if the link turns out to be gone, and a
/// session deliberately cannot be copied out, so the work is split either
/// side of the lock rather than the session being moved across it.
pub(super) fn build(
    session: &Session,
    recipient: &[u8; RECIPIENT_BYTES],
    count: u32,
) -> Option<(Gateway, [u8; RECIPIENT_BYTES], usize, Vec<Encoded>)> {
    let (mut identity, mut encryption, mut gateway) = ([0u8; 32], [0u8; 32], [0u8; 32]);
    identity.copy_from_slice(&recipient[..32]);
    encryption.copy_from_slice(&recipient[32..64]);
    gateway.copy_from_slice(&recipient[64..96]);

    let prepared = ready(session, 0).ok()?;
    let (via, count) = (&session.gateway.identity, count as usize);
    let surbs = build_supply(via, &prepared.identity, count, session.serial)?;
    let addressed = Addressed {
        destination: &identity,
        destination_encryption: &encryption,
        destination_gateway: &gateway,
        our_identity: &prepared.identity,
        ack_key: &prepared.ack_key,
        home: &prepared.home,
        sender_tag: &session.sender_tag,
        reply_surbs: &surbs,
    };
    let message = repliable_additional_surbs(&session.sender_tag, &surbs);
    let packets = encode_built(&addressed, message)?;
    Some((session.gateway, *recipient, surbs.len(), packets))
}

/// What a top up needs on the wire: the gateway, who it is for, how many
/// blocks, the packets, and how many the far end is then believed to hold.
type Built = Option<Option<((Gateway, [u8; RECIPIENT_BYTES], usize, Vec<Encoded>), u32)>>;

pub(super) fn send(_tcp_port: u32, built: Built, what: &[u8]) {
    let Some(Some(((_via, recipient, sent, mut packets), held))) = built else {
        return;
    };
    trace::say_two(what, sent as u64, held as u64);
    let frames =
        packets.iter_mut().map(|p| Frame::Sphinx(core::mem::take(&mut p.packet))).collect();
    // Reply blocks lost on the way are blocks the far end believes it was
    // never sent, and a stream that stalls at its reserve: held until each
    // fragment is acknowledged, like any other message, once the sending
    // clock has let the last of them out.
    let done = Done::TopUp { recipient, fragments: packets };
    if crate::server::enqueue(None, frames, done) != E_OK {
        trace::say(b"top up: the send queue is full, not sent");
    }
}
