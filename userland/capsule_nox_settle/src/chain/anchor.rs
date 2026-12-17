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

//! The block settle proves storage against. Its number is the head two hosts
//! confirm; the header one host sends for it must hash to the hash that host
//! named, and a second host must name the same hash. The state root comes
//! from the hashed header bytes. Until a light client checks the hash itself,
//! the block rests on two hosts agreeing on one hash, and every word read at
//! it rests on that hash alone.

use alloc::vec::Vec;

use nonos_eth_rpc::{object_for_id, parse_block, request_block, request_proof};
use nonos_nox_config::{Pin, PinnedCode};
use nonos_settle_proto::{EIO, EPROTO};

use super::proof_check::{header_root, proven_words, result_object};
use crate::net::Rpc;

pub struct Anchor {
    pub number: u64,
    pub state_root: [u8; 32],
}

pub fn anchor(rpc: &mut Rpc, chain_id: u64) -> Result<Anchor, i32> {
    let number = super::head::head(rpc, chain_id)?;
    let ask = request_block(number, 2);
    let first = rpc.call(chain_id, &ask)?;
    let (hash, state_root) = header_root(result_object(&first).ok_or(EPROTO)?, number)?;
    let second = rpc.call_second(chain_id, &ask)?;
    match object_for_id(&second, 2).and_then(parse_block) {
        Some((n, h)) if n == number && h == hash => Ok(Anchor { number, state_root }),
        Some(_) => Err(EIO),
        None => Err(EPROTO),
    }
}

/// The words of `pin`'s contract at `slots`, proven at `anchor`. A contract
/// pinned by its whole runtime must hold exactly that code by the same
/// proof, so a host cannot swap the contract either.
pub fn proven(
    rpc: &mut Rpc,
    chain_id: u64,
    anchor: &Anchor,
    pin: &Pin,
    slots: &[[u8; 32]],
) -> Result<Vec<[u8; 32]>, i32> {
    let resp = rpc.call(chain_id, &request_proof(&pin.address, slots, anchor.number, 3))?;
    let obj = result_object(&resp).ok_or(EPROTO)?;
    let (code_hash, words) = proven_words(obj, &anchor.state_root, &pin.address, slots)?;
    // Only a whole-runtime pin can be held to the proven code hash; a proxy
    // pin or an unread one would let any code at the address answer.
    match pin.code {
        PinnedCode::Runtime(h) if h == code_hash => Ok(words),
        PinnedCode::Runtime(_) | PinnedCode::NoxFinal { .. } | PinnedCode::Unread => Err(EPROTO),
    }
}
