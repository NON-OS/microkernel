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
//! OWNED (op 23), from the market install gate and the store: the
//! the order of the meter for a listing it bought outright on NoxWorkSettlement.
//!
//!   ask    chain_id u64 | listing_id[32]
//!   reply  order_id[32] | meter[20], or ENOENT for a listing not bought
//!
//! The reply is the word of the meter only for which order to read; the gate
//! reads the order itself from the chain (settle view 82).

use alloc::vec::Vec;

use crate::cursor::Cursor;

pub const OWNED_ASK_LEN: usize = 8 + 32;
pub const OWNED_REPLY_LEN: usize = 32 + 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OwnedAsk {
    pub chain_id: u64,
    pub listing_id: [u8; 32],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct OwnedReply {
    pub order_id: [u8; 32],
    /// The address of the meter: the buyer of the order, if the order is its own.
    pub meter: [u8; 20],
}

impl OwnedAsk {
    pub fn encode(&self) -> Vec<u8> {
        [&self.chain_id.to_le_bytes()[..], &self.listing_id].concat()
    }

    pub fn parse(b: &[u8]) -> Option<OwnedAsk> {
        let mut r = Cursor::new(b);
        let ask = OwnedAsk { chain_id: r.u64()?, listing_id: r.fixed()? };
        r.end(ask)
    }
}

impl OwnedReply {
    pub fn encode(&self) -> Vec<u8> {
        [&self.order_id[..], &self.meter].concat()
    }

    pub fn parse(b: &[u8]) -> Option<OwnedReply> {
        let mut r = Cursor::new(b);
        let reply = OwnedReply { order_id: r.fixed()?, meter: r.fixed()? };
        r.end(reply)
    }
}
