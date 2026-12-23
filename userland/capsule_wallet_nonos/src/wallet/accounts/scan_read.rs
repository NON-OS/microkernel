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

//! The one batch that asks whether addresses were ever used, and its answer.
//! For each: the transactions it sent, its ETH, and every token the wallet
//! knows on the network. Pure.

use alloc::vec::Vec;

use nonos_eth_rpc::{
    object_for_id, parse_quantity32, parse_u64, request_balance, request_batch, request_chain_id,
    request_eth_call, request_nonce_latest,
};

const ID_CHAIN: u64 = 1;
/// The ids of address `i` start at ID_FIRST + STEP * i.
const ID_FIRST: u64 = 100;
const STEP: u64 = 10;
/// keccak256("balanceOf(address)"), its first four bytes.
const BALANCE_OF: [u8; 4] = [0x70, 0xa0, 0x82, 0x31];

fn ids(i: usize) -> [u64; 2] {
    let at = ID_FIRST + STEP * i as u64;
    [at, at + 1]
}

/// The batch asking after `addresses`, with each of `tokens`.
pub fn request(addresses: &[[u8; 20]], tokens: &[[u8; 20]]) -> Vec<u8> {
    let mut parts = Vec::from([request_chain_id(ID_CHAIN)]);
    for (i, a) in addresses.iter().enumerate() {
        let [nonce, eth] = ids(i);
        parts.push(request_nonce_latest(a, nonce));
        parts.push(request_balance(a, eth));
        let mut call = [0u8; 36];
        call[..4].copy_from_slice(&BALANCE_OF);
        call[16..].copy_from_slice(a);
        parts.extend((eth + 1..).zip(tokens).map(|(id, t)| request_eth_call(t, &call, id)));
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    request_batch(&refs)
}

/// Whether each of `count` addresses was ever used, or None unless the
/// network `chain` answered everything asked: an answer that is missing is
/// never taken for an address that was not used.
pub fn answer(resp: &[u8], chain: u64, count: usize, tokens: usize) -> Option<Vec<bool>> {
    (object_for_id(resp, ID_CHAIN).and_then(parse_u64)? == chain).then_some(())?;
    let one = |i: usize| {
        let [nonce, eth] = ids(i);
        let sent = parse_u64(object_for_id(resp, nonce)?)?;
        let mut used = sent > 0;
        for id in eth..=eth + tokens as u64 {
            used |= held(object_for_id(resp, id)?, id > eth)?;
        }
        Some(used)
    };
    (0..count).map(one).collect()
}

/// Whether a balance is above zero. A token with no code on this network
/// answers "0x", and nobody holds any of it.
fn held(obj: &[u8], token: bool) -> Option<bool> {
    let empty = b"\"result\":\"0x\"";
    if token && obj.windows(empty.len()).any(|w| w == empty) {
        return Some(false);
    }
    parse_quantity32(obj).map(|b| b.iter().any(|x| *x != 0))
}
