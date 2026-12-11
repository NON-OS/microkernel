// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The legs of this driver in the leave phase (block_device::leave): a flush on
//! each instance started, as the host holds a cache for each disk.

use alloc::vec;
use alloc::vec::Vec;

use super::super::instances::INSTANCES;
use super::super::protocol::{decode_response, encode_request, OP_FLUSH};
use super::super::state;
use super::seq::next_request_id;
use super::transport::{SENDER_NAME, TRANSPORT_LOCKS};
use crate::hardware::block_device::leave::{Leg, Wire};

const BUDGET_MS: u64 = 5_000;

pub(crate) fn leave_leg() -> Vec<Leg> {
    let mut legs = Vec::new();
    for ((at, lock), n) in INSTANCES.iter().zip(TRANSPORT_LOCKS.iter()).zip(0..state::started()) {
        let Some(st) = state::state(n) else { continue };
        let id = next_request_id();
        let request = vec![(id, encode_request(OP_FLUSH, 0, id, &[]))];
        // The wire as the leave phase holds it: the lock of the round trip itself, so
        // its request is never sent behind the request of another caller or its reply
        // taken by one.
        let wire = Wire {
            lock,
            sender: SENDER_NAME,
            reply_inbox: at.reply_inbox,
            state: st,
            decode: decode_response,
        };
        legs.extend(Leg::new(at.name, BUDGET_MS, wire, request));
    }
    legs
}
