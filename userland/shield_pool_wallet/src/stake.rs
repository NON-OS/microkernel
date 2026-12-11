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

//! The stake of the pool at the ERC-4337 EntryPoint. Bundlers carry the
//! operations of a staked account; an operation of an unstaked pool is
//! one the wallet sends itself, or not at all.

use nonos_eth_rpc::{parse_call_word, request_eth_call};
use shielded_pool_core::account::ENTRY_POINT;
use stark8::keccak::keccak256;

use crate::{Chain, Stop};

fn low(word: &[u8; 32]) -> Option<u128> {
    let (high, low) = word.split_at(16);
    high.iter().all(|b| *b == 0).then(|| low.try_into().map(u128::from_be_bytes).ok()).flatten()
}

/// The wei staked for `pool` now: what `getDepositInfo` of the EntryPoint
/// names, or zero when the stake is not locked in.
pub fn stake(chain: &mut dyn Chain, pool: &[u8; 20]) -> Result<u128, Stop> {
    let mut call = keccak256(b"getDepositInfo(address)").get(..4).ok_or(Stop::Reply)?.to_vec();
    call.extend([0u8; 12]);
    call.extend(pool);
    let reply = chain.ask(&request_eth_call(&ENTRY_POINT, &call, 1)).map_err(Stop::Chain)?;
    let word = |i| parse_call_word(&reply, i).as_ref().and_then(low).ok_or(Stop::Reply);
    let (staked, amount, leaving) = (word(1)?, word(2)?, word(4)?);
    Ok(if staked == 1 && leaving == 0 { amount } else { 0 })
}
