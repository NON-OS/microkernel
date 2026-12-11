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

//! A paid install on NoxWorkSettlement: its `Purchased` event. The NOX
//! goes to the settlement, not to the creator, so the event is what proves
//! the buyer paid for this listing.

use super::types::Purchase;
use crate::hex::decode_fixed;
use crate::logs::RawLog;

/// `keccak256("Purchased(bytes32,bytes32,address,uint256,bool)")`.
pub const PURCHASED_TOPIC: [u8; 32] = [
    0x1e, 0x40, 0xff, 0x05, 0x20, 0x36, 0xc4, 0xd4, 0xc2, 0xb8, 0x4b, 0xd2, 0xc0, 0x8e, 0xa2, 0xe3,
    0x9a, 0xc7, 0x5f, 0xb7, 0xf0, 0x72, 0xbf, 0x57, 0x64, 0xee, 0xd9, 0xf5, 0x49, 0x84, 0x0a, 0x7f,
];

fn word(hex: &[u8]) -> Option<[u8; 32]> {
    let mut w = [0u8; 32];
    decode_fixed(hex, &mut w).then_some(w)
}

/// If this log is the settlement `Purchased` of `listing_id` for at
/// least `min_price`, the purchase; otherwise `None`. Every word is read
/// strictly: an address with high bits, a price past u128 or a flag other
/// than 0 or 1 is no purchase.
pub(super) fn purchased(
    log: &RawLog<'_>,
    settlement: &[u8; 20],
    listing_id: &[u8; 32],
    min_price: u128,
) -> Option<Purchase> {
    let mut addr = [0u8; 20];
    if !decode_fixed(log.address, &mut addr) || &addr != settlement || log.topic_count != 4 {
        return None;
    }
    if word(log.topics[0])? != PURCHASED_TOPIC || word(log.topics[2])? != *listing_id {
        return None;
    }
    let (order_id, buyer_word) = (word(log.topics[1])?, word(log.topics[3])?);
    let hex = log.data.strip_prefix(b"0x").unwrap_or(log.data);
    let mut data = [0u8; 64];
    if hex.len() != 128 || !decode_fixed(hex, &mut data) {
        return None;
    }
    let zero = |b: &[u8]| b.iter().all(|x| *x == 0);
    if !zero(&buyer_word[..12]) || !zero(&data[..16]) || !zero(&data[32..63]) || data[63] > 1 {
        return None;
    }
    let price = u128::from_be_bytes(data[16..32].try_into().ok()?);
    if price < min_price {
        return None;
    }
    let mut buyer = [0u8; 20];
    buyer.copy_from_slice(&buyer_word[12..]);
    Some(Purchase { order_id, buyer, price, escrowed: data[63] == 1 })
}
