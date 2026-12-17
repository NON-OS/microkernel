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

//! The block settle proves storage against. On mainnet it is the execution
//! block of a beacon head the sync committee signed (light.rs), from a
//! checkpoint built in; no RPC host is trusted for it. On the local test
//! chain of a devnet build, which has no beacon chain, it is the head two
//! hosts confirm, whose header must hash to the hash both name. Any other
//! chain has no anchor, so nothing is proven there.

use alloc::vec::Vec;

use nonos_eth_rpc::request_proof;
#[cfg(feature = "devnet")]
use nonos_eth_rpc::{object_for_id, parse_block, request_block};
use nonos_nox_config::{Pin, PinnedCode, MAINNET};
#[cfg(feature = "devnet")]
use nonos_settle_proto::EIO;
use nonos_settle_proto::{ENOENT, EPROTO};

#[cfg(feature = "devnet")]
use super::header_check::header_root;
use super::light::light_head;
use super::proof_check::{proven_words, result_object};
use crate::net::{beacon_get, Rpc, BEACON_HOSTS};
use crate::settle::Settle;

/// The finalized beacon block root at slot 15891840, as two beacon nodes of
/// different operators served it on 2026-12-17.
const MAINNET_CHECKPOINT: [u8; 32] = [
    0xe9, 0xb2, 0xc1, 0xd9, 0xcb, 0xbb, 0xc0, 0x13, 0x12, 0x32, 0x81, 0x8a, 0x03, 0x4a, 0xe5, 0x7b,
    0x14, 0x31, 0xb0, 0xb9, 0x3b, 0xb9, 0xdb, 0x38, 0x60, 0xd9, 0x54, 0x8a, 0x8d, 0x5c, 0x72, 0x9d,
];

pub struct Anchor {
    pub number: u64,
    pub state_root: [u8; 32],
    /// The block time, which a view of the chain such as `reproduced` reads.
    pub timestamp: u64,
}

pub fn anchor(s: &mut Settle, chain_id: u64) -> Result<Anchor, i32> {
    match chain_id {
        MAINNET => {
            let hosts = BEACON_HOSTS.len();
            let head = light_head(&mut s.light, &MAINNET_CHECKPOINT, hosts, &mut beacon_get)?;
            Ok(Anchor {
                number: head.number,
                state_root: head.state_root,
                timestamp: head.timestamp,
            })
        }
        #[cfg(feature = "devnet")]
        nonos_nox_config::DEVNET => two_hosts(&mut s.rpc, chain_id),
        _ => Err(ENOENT),
    }
}

#[cfg(feature = "devnet")]
fn two_hosts(rpc: &mut Rpc, chain_id: u64) -> Result<Anchor, i32> {
    let number = super::head::head(rpc, chain_id)?;
    let ask = request_block(number, 2);
    let first = rpc.call(chain_id, &ask)?;
    let header = header_root(result_object(&first).ok_or(EPROTO)?, number)?;
    let second = rpc.call_second(chain_id, &ask)?;
    match object_for_id(&second, 2).and_then(parse_block) {
        Some((n, h)) if n == number && h == header.hash => {
            Ok(Anchor { number, state_root: header.state_root, timestamp: header.timestamp })
        }
        Some(_) => Err(EIO),
        None => Err(EPROTO),
    }
}

/// The words at `slots` of the contract `pin` names, proven at `anchor`. A contract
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
