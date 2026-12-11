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

//! Routing one opened relay message by its command.

use crate::cell::{body, unpack, PAYLOAD_BYTES};
use crate::cell::{RELAY_CONNECTED, RELAY_DATA, RELAY_END, RELAY_SENDME, RELAY_TRUNCATED};
use crate::circuit::CircuitStage;
use crate::trace;

use super::super::state::Manager;
use super::data::data;
use super::status::{connected, ended, granted, stream_granted};

pub(crate) fn deliver(
    state: &mut Manager,
    index: usize,
    hop: usize,
    payload: &[u8; PAYLOAD_BYTES],
    now: u64,
) {
    let header = unpack(payload);
    let Some(body) = body(payload) else { return };
    match header.command {
        RELAY_DATA => data(state, index, hop, header.stream, body),
        RELAY_CONNECTED => connected(state, index, header.stream, body),
        RELAY_END => ended(state, index, header.stream, body, now),
        /* Stream id zero is the window of the circuit; any other id is that
         * stream (tor-spec 7.4). */
        RELAY_SENDME if header.stream == 0 => granted(state, index, hop),
        RELAY_SENDME => stream_granted(state, index, header.stream),
        RELAY_TRUNCATED => truncated(state, index, body),
        /* Rendezvous and introduction replies go to the lookup that owns
         * the circuit; on any other circuit they mean nothing. */
        command if crate::onion::cells::is_onion_reply(command) => {
            super::super::onion::inbound(state, index, hop, command, body)
        }
        _ => {}
    }
}

/*
 * Not ignorable, unlike padding. TRUNCATED says the circuit is now shorter than
 * this side believes: a hop beyond the sender is gone, so the exit this circuit
 * was built to is no longer on the end of it. Dropping the message would leave
 * the circuit looking Open while every cell addressed to the exit went nowhere,
 * and every stream on it would hang until its deadline rather than fail and be
 * retried on another path.
 */
fn truncated(state: &mut Manager, index: usize, body: &[u8]) {
    let why = body.first().copied().unwrap_or(0);
    trace::say_two(b"circuit truncated", state.circuits[index].id as u64, why as u64);
    state.circuits[index].stage = CircuitStage::Dead;
    super::super::end_streams::end_streams(state, index);
}
