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

//! OP_PURCHASED. Request: chain_hash(chain_id, tx_hash). Reply body, the
//! Purchased event NoxWorkSettlement emitted in that transaction, the proof
//! of a paid install: order_id[32] | listing_id[32] | buyer[20] | price u128
//! | escrowed u8. EAGAIN while unmined; ENOENT if it reverted or emitted none.

use nonos_eth_rpc::Log;

use crate::bytes::fixed;
use crate::opened_log::{addr, num};

pub const PURCHASED: &str = "Purchased(bytes32,bytes32,address,uint256,bool)";
/// keccak256(PURCHASED), pinned by a test.
pub const PURCHASED_TOPIC: [u8; 32] = [
    0x1e, 0x40, 0xff, 0x05, 0x20, 0x36, 0xc4, 0xd4, 0xc2, 0xb8, 0x4b, 0xd2, 0xc0, 0x8e, 0xa2, 0xe3,
    0x9a, 0xc7, 0x5f, 0xb7, 0xf0, 0x72, 0xbf, 0x57, 0x64, 0xee, 0xd9, 0xf5, 0x49, 0x84, 0x0a, 0x7f,
];
pub const PURCHASED_LEN: usize = 32 + 32 + 20 + 16 + 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Purchased {
    pub order_id: [u8; 32],
    pub listing_id: [u8; 32],
    pub buyer: [u8; 20],
    pub price: u128,
    /// Held until delivery is confirmed, collected or judged.
    pub escrowed: bool,
}

impl Purchased {
    /// The event from its log, every word read strictly; None for any other
    /// event or shape.
    pub fn from_log(topics: &[[u8; 32]], data: &[u8]) -> Option<Purchased> {
        let [t0, order_id, listing_id, buyer] = topics else { return None };
        if *t0 != PURCHASED_TOPIC || data.len() != 2 * 32 {
            return None;
        }
        let flag = num(data.get(32..)?, 1)?;
        Some(Purchased {
            order_id: *order_id,
            listing_id: *listing_id,
            buyer: addr(buyer)?,
            price: num(data.get(..32)?, 16)?,
            escrowed: match flag {
                0 => false,
                1 => true,
                _ => return None,
            },
        })
    }

    /// The paid install a receipt proves: the first Purchased log the
    /// Settlement at `settlement` emitted. A Purchased log of any other
    /// contract, which anyone can deploy and make emit, proves nothing.
    pub fn in_receipt(logs: &[Log], settlement: &[u8; 20]) -> Option<Purchased> {
        logs.iter()
            .filter(|l| l.address == *settlement)
            .find_map(|l| Purchased::from_log(&l.topics, &l.data))
    }

    pub fn encode(&self) -> [u8; PURCHASED_LEN] {
        let mut out = [0u8; PURCHASED_LEN];
        out[..32].copy_from_slice(&self.order_id);
        out[32..64].copy_from_slice(&self.listing_id);
        out[64..84].copy_from_slice(&self.buyer);
        out[84..100].copy_from_slice(&self.price.to_le_bytes());
        out[100] = u8::from(self.escrowed);
        out
    }

    pub fn parse(b: &[u8]) -> Option<Self> {
        if b.len() != PURCHASED_LEN {
            return None;
        }
        let escrowed = match b.get(100)? {
            0 => false,
            1 => true,
            _ => return None,
        };
        Some(Purchased {
            order_id: fixed(b, 0)?,
            listing_id: fixed(b, 32)?,
            buyer: fixed(b, 64)?,
            price: u128::from_le_bytes(fixed(b, 84)?),
            escrowed,
        })
    }
}
