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

//! The base units in one unit of an asset, as the pool counts it.

use nonos_eth_rpc::{parse_call_word, request_eth_call, string_field};
use shielded_pool_core::note::{is_token, Asset};
use shielded_pool_core::pool::{unit_for, UNIT};
use stark8::keccak::keccak256;

use crate::{Chain, Stop};

/// The one word of a reply; None for an answer of any other length, as the
/// pool reads `decimals()`: no word, or more than one.
pub(crate) fn one_word(reply: &[u8]) -> Option<[u8; 32]> {
    let one = string_field(reply, b"result").map(<[u8]>::len) == Some(66);
    parse_call_word(reply, 0).filter(|_| one)
}

/// The one word `to` answers `data` with, or None.
fn word_of(chain: &mut dyn Chain, to: &[u8; 20], data: &[u8]) -> Result<Option<[u8; 32]>, Stop> {
    let reply = chain.ask(&request_eth_call(to, data, 1)).map_err(Stop::Chain)?;
    Ok(one_word(&reply))
}

pub(crate) fn low(word: &[u8; 32]) -> Option<u128> {
    let (high, low) = word.split_at(16);
    high.iter().all(|b| *b == 0).then(|| low.try_into().map(u128::from_be_bytes).ok()).flatten()
}

/// The base units in one unit of `asset` on `pool`: 10^9 wei for ETH; for
/// a token the figure the pool stored when it first took it, and before
/// that the one it will store, from the `decimals()` of the token. A
/// token whose decimals the pool refuses is refused here, and so is one
/// with no code or no readable `decimals()`: the pool guesses no figure.
pub fn unit(chain: &mut dyn Chain, pool: &[u8; 20], asset: &Asset) -> Result<u128, Stop> {
    if !is_token(asset) {
        return Ok(UNIT);
    }
    let mut call = keccak256(b"unit_of(address)").get(..4).ok_or(Stop::Reply)?.to_vec();
    call.extend([0u8; 12]);
    call.extend(asset);
    let stored = word_of(chain, pool, &call)?.as_ref().and_then(low).ok_or(Stop::Reply)?;
    if stored != 0 {
        return Ok(stored);
    }
    let selector = keccak256(b"decimals()");
    let word = word_of(chain, asset, selector.get(..4).ok_or(Stop::Reply)?)?.ok_or(Stop::Asset)?;
    let decimals = low(&word).and_then(|d| u32::try_from(d).ok()).ok_or(Stop::Asset)?;
    unit_for(Some(decimals)).ok_or(Stop::Asset)
}
