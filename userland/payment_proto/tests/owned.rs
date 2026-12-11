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
//! OWNED ask and reply.

use nonos_payment_proto::*;

#[test]
fn the_ask_is_a_chain_and_a_listing() {
    let ask = OwnedAsk { chain_id: 31_337, listing_id: [7; 32] };
    let b = ask.encode();
    assert_eq!(b.len(), OWNED_ASK_LEN);
    assert_eq!(&b[..8], &31_337u64.to_le_bytes());
    assert_eq!(OwnedAsk::parse(&b), Some(ask));
    assert_eq!(OwnedAsk::parse(&b[..OWNED_ASK_LEN - 1]), None);
    assert_eq!(OwnedAsk::parse(&[&b[..], &[0]].concat()), None);
}

#[test]
fn the_reply_is_an_order_and_its_buyer() {
    let reply = OwnedReply { order_id: [9; 32], meter: [0x3C; 20] };
    let b = reply.encode();
    assert_eq!(b.len(), OWNED_REPLY_LEN);
    assert_eq!((&b[..32], &b[32..]), (&[9u8; 32][..], &[0x3C; 20][..]));
    assert_eq!(OwnedReply::parse(&b), Some(reply));
    assert_eq!(OwnedReply::parse(&b[1..]), None);
    assert_eq!(OwnedReply::parse(&[&b[..], &[0]].concat()), None);
}

#[test]
fn owned_is_op_23() {
    assert_eq!((OP_BUY, OP_OWNED), (22, 23));
}
