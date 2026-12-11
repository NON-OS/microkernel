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

//! Open the account of the recovery words on one deployment of the pool.

use shield_pool_wallet::{Pool, Session};
use shield_wire::unhex;

use super::pool_session::{remember, SESSION};
use super::{refuse, Answer};

/// Fields: the chain id, the 0x address of the pool, the block of its
/// deployment, the words. The refusal never repeats the words.
pub fn pool_open(f: &[&str]) -> Answer {
    let [chain, pool, deployed, words] = f else {
        return refuse("Name the chain, the pool, its block and the recovery words.");
    };
    let (Ok(chain_id), Ok(deployed)) = (chain.parse::<u64>(), deployed.parse::<u64>()) else {
        return refuse("The chain id and the block are numbers.");
    };
    let address = unhex(pool).and_then(|b| <[u8; 20]>::try_from(b).ok());
    let Some(address) = address else { return refuse("The pool is a 0x address.") };
    if super::pool_node::hosts(chain_id).is_none() {
        return refuse("The pool is read on Ethereum mainnet or Sepolia.");
    }
    let session = Session::open(words, Pool { chain_id, address }, deployed)
        .map_err(|stop| stop.to_string())?;
    let v = remember(&session, false)?;
    *SESSION.lock().map_err(|_| String::from("the shield is busy"))? = Some(session);
    Ok(v)
}

#[cfg(test)]
#[path = "pool_open_test.rs"]
mod tests;
