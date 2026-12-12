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
//! The calls of a deposit or a spend: one or two heads, each whole, and
//! the data of a call put together from its pieces only when every piece
//! is hex and the bytes left add up to the length the head named.

use crate::shield::pool_plan::{calls_from, cost_from, piece_into, CallHead, DATA_MAX, NO_PLAN};

const POOL: &str = "0x266f9e0225530f2069c2bef4f217def6f54d154c";
const TOKEN: &str = "0xa0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0";

#[test]
fn an_eth_deposit_is_one_call_and_a_token_deposit_two() {
    let eth =
        format!("unit=1000000000000\ncost=5000000000000\ncm=0x01\ncall={POOL}|5000000000000|1284");
    let calls = calls_from(&eth).expect("calls");
    assert_eq!(calls.len(), 1);
    assert_eq!((calls[0].wei, calls[0].len), (5_000_000_000_000, 1284));
    assert_eq!(cost_from(&eth), Ok(5_000_000_000_000));
    let token = format!("cost=5000\ncall={TOKEN}|0|68\ncall={POOL}|0|1284");
    let calls = calls_from(&token).expect("calls");
    assert_eq!(calls[0], CallHead { to: [0xa0; 20], wei: 0, len: 68 });
    assert_eq!(calls[1].wei, 0);
}

#[test]
fn no_call_three_calls_or_a_garbled_head_is_refused() {
    let refused = |b: &str| assert_eq!(calls_from(b), Err(NO_PLAN));
    refused("cost=1");
    refused(&format!("call={POOL}|0|68\ncall={POOL}|0|68\ncall={POOL}|0|68"));
    refused(&format!("call={POOL}|0"));
    refused(&format!("call={POOL}|0|68|1"));
    refused(&format!("call={POOL}|-1|68"));
    refused(&format!("call={POOL}|0|3"));
    refused(&format!("call={POOL}|0|{}", DATA_MAX + 1));
    refused(&format!("call={}|0|68", &POOL[2..]));
    assert_eq!(cost_from("cost=0"), Err(NO_PLAN));
    assert_eq!(cost_from("unit=1"), Err(NO_PLAN));
}

#[test]
fn the_pieces_of_a_call_add_up_to_its_length() {
    let mut data = Vec::new();
    assert_eq!(piece_into(&mut data, 6, "data=0x095ea7b3\nleft=2"), Ok(2));
    assert_eq!(piece_into(&mut data, 6, "data=0xFFee\nleft=0"), Ok(0));
    assert_eq!(data, [0x09, 0x5e, 0xa7, 0xb3, 0xff, 0xee]);
}

#[test]
fn a_piece_that_does_not_fit_is_refused_and_adds_nothing() {
    let mut data = vec![1u8, 2];
    let mut refused = |b: &str| {
        assert_eq!(piece_into(&mut data, 6, b), Err(NO_PLAN));
        assert_eq!(data, [1, 2]);
    };
    refused("data=0x0304\nleft=1");
    refused("data=0x0304\nleft=3");
    refused("data=0x030405060708\nleft=0");
    refused("data=0x\nleft=4");
    refused("data=0x030\nleft=2");
    refused("data=0x03zz\nleft=2");
    refused("data=0304\nleft=2");
    refused("data=0x0304");
    refused("left=2");
}
