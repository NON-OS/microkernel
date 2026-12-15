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

//! The pool is the one the config pins (nonos_nox_config
//! MAINNET_SHIELD_POOL), and nothing else is opened, read or paid. An
//! account opens only on that address; before every read and every call
//! made to be signed, the chain the hosts serve and the code at the address
//! are asked, each of two hosts (pool_hosts), and the keccak-256 of that
//! code must be the pinned runtime.

use nonos_eth_rpc::{hex_bytes, parse_u64, request_chain_id, request_code, string_field};
use nonos_nox_config::{deployed, pin_matches, Contract, Pin, PinnedCode};
use shield_pool_wallet::{Chain, Pool};
use stark8::keccak::keccak256;

pub(super) const NOT_PINNED: &str = "This system reads only the pool its config pins on this \
                                     chain, and this is another.";
pub(super) const OTHER_CHAIN: &str = "The nodes answered for another chain than the pool. \
                                      Nothing was read or made.";
pub(super) const NOT_THE_CODE: &str = "The code at the pool address is not the checked \
                                       deployment. Nothing was read or made.";

/// The pin of the pool on a chain. The local test chain of a development
/// image (P5) is a fork of mainnet, so the pool there is the mainnet pool,
/// at its address and with its code, once the fork is past its block.
fn pin_on(chain_id: u64) -> Option<Pin> {
    #[cfg(feature = "devnet")]
    if chain_id == nonos_nox_config::DEVNET {
        return Some(nonos_nox_config::MAINNET_SHIELD_POOL);
    }
    deployed(chain_id, Contract::ShieldPool).ok()
}

/// The pin of `pool`: its runtime whole, at exactly its address.
pub(super) fn pinned(pool: &Pool) -> Result<Pin, String> {
    let pin = pin_on(pool.chain_id).ok_or(NOT_PINNED)?;
    let whole = matches!(pin.code, PinnedCode::Runtime(_));
    (whole && pin.address == pool.address).then_some(pin).ok_or_else(|| NOT_PINNED.into())
}

/// The chain id and the code at `pool`, held to its pin. `chain` holds each
/// answer to a second host, so both hosts are of the chain and hold the code.
pub(super) fn guard(chain: &mut dyn Chain, pool: &Pool) -> Result<(), String> {
    let pin = pinned(pool)?;
    if parse_u64(&chain.ask(&request_chain_id(1))?) != Some(pool.chain_id) {
        return Err(String::from(OTHER_CHAIN));
    }
    let reply = chain.ask(&request_code(&pin.address, 1))?;
    let mut code = string_field(&reply, b"result").and_then(hex_bytes).ok_or(NOT_THE_CODE)?;
    let held = pin_matches(&pin, None, &mut code, keccak256);
    held.then_some(()).ok_or_else(|| NOT_THE_CODE.into())
}

#[cfg(test)]
#[path = "pool_pin_test.rs"]
mod tests;

#[cfg(test)]
#[path = "pool_devnet_test.rs"]
mod devnet_tests;
