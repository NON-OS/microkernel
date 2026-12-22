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

//! `encode_fragment`: one fragment sealed into a packet of its own, with a
//! fresh acknowledgement, route and key agreement.

use alloc::vec::Vec;

use super::encode_message::Addressed;
use super::seal::{delay_ms, hop_delays_for, seal_one};
use crate::ack::ledger::first_wait_ms;
use crate::ack::{build_surb_ack, FRAG_ID_BYTES};
use crate::payload::build_payload;

/// Seal one fragment into a packet of its own, with a fresh acknowledgement,
/// a fresh route and a fresh key agreement.
///
/// A resend comes through here too. Nothing of the first packet is reused,
/// so the two cannot be told for copies of each other by any mix that sees
/// both, and neither is a replay a mix would refuse. Returns the packet and
/// how long to wait for its acknowledgement.
pub fn encode_fragment(
    addressed: &Addressed<'_>,
    frag_id: [u8; FRAG_ID_BYTES],
    fragment: &[u8],
) -> Option<(Vec<u8>, i64)> {
    let Some(home_delays) = hop_delays_for(addressed.home.len()) else {
        crate::trace::say(b"build: no delays for the route home");
        return None;
    };
    let ack = match build_surb_ack(
        addressed.home,
        &home_delays,
        addressed.our_identity,
        addressed.ack_key,
        frag_id,
    ) {
        Ok(ack) => ack,
        Err(_) => {
            crate::trace::say(b"build: could not build the acknowledgement");
            return None;
        }
    };

    let Ok(payload) = build_payload(&ack, addressed.destination_encryption, fragment) else {
        crate::trace::say(b"build: could not seal the payload");
        return None;
    };
    let Some((packet, out_ms)) =
        seal_one(addressed.destination, addressed.destination_gateway, &payload)
    else {
        crate::trace::say_num(b"build: could not seal the packet, bytes", payload.len() as u64);
        return None;
    };
    Some((packet, first_wait_ms(out_ms, delay_ms(&home_delays))))
}
