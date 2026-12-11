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
//! Reading a message another client sent this one: the padding stripped,
//! then, for a repliable message, the sender tag and the reply blocks it
//! handed over stepped past to the data. A message of any other type, or
//! one carrying no data, is not one this client reads.

use super::repliable::unpad;
use super::types::{SENDER_TAG_SIZE, SURB_BASE_BYTES, TAG_DATA, TYPE_REPLIABLE};
use crate::sphinx::constants::PAYLOAD_KEY_SEED_SIZE;

/// The data a reassembled, padded message carries.
pub fn data_of(padded: &[u8]) -> Option<&[u8]> {
    let message = unpad(padded)?;
    let (&kind, rest) = message.split_first()?;
    if kind != TYPE_REPLIABLE || rest.len() < SENDER_TAG_SIZE + 5 {
        return None;
    }
    let rest = &rest[SENDER_TAG_SIZE..];
    if rest[0] != TAG_DATA {
        return None;
    }
    let count = u16::from_be_bytes([rest[1], rest[2]]) as usize;
    let hops = rest[3] as usize;
    let block = SURB_BASE_BYTES + hops * PAYLOAD_KEY_SEED_SIZE;
    let blocks = count.checked_mul(block)?;
    rest.get(5 + blocks..)
}
