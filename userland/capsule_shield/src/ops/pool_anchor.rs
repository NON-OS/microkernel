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

//! After every read of the pool, and before a deposit or a spend is
//! planned, the tree the session built from the logs is held to the pool
//! itself: the root the pool keeps for that count, the count, and the leaf
//! of each payment still waiting in the queue. A node that hid an event,
//! made one up, held back the newest transfers or mixed nodes mid read
//! cannot match all three, and each is asked of two hosts (pool_hosts).
//! The waiting payments asked are the oldest QUEUED of every wallet, the
//! same set for any wallet, never this wallet alone, so the questions do
//! not tell a node which payments are its own.

use nonos_eth_rpc::{parse_call_word, request_eth_call};
use shield_pool_wallet::{Chain, Session};
use stark8::keccak::keccak256;

pub(super) const HIDDEN: &str = "The events the nodes gave do not build the tree the pool \
                                 holds: a node hid or made up events, or the chain moved \
                                 under them. Nothing was shown or made; the next read \
                                 starts again from the pool's first block.";
pub(super) const MOVED: &str = "The pool counts another number of transfers than were read: a \
                                node held back the newest, or one landed while reading. \
                                Nothing was shown or made; read the pool again.";

/// The waiting payments held to the queue, the oldest first.
pub(super) const QUEUED: usize = 64;

/// The word `signature` answers at `pool`, with one word argument if any.
fn word(
    chain: &mut dyn Chain,
    pool: &[u8; 20],
    signature: &str,
    arg: Option<u64>,
) -> Result<[u8; 32], String> {
    let mut data = keccak256(signature.as_bytes()).get(..4).unwrap_or_default().to_vec();
    if let Some(a) = arg {
        data.extend([0u8; 24]);
        data.extend(a.to_be_bytes());
    }
    let reply = chain.ask(&request_eth_call(pool, &data, 1))?;
    parse_call_word(&reply, 0).ok_or_else(|| String::from(HIDDEN))
}

fn count_word(count: u64) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[24..].copy_from_slice(&count.to_be_bytes());
    w
}

/// The waiting indices asked of the queue: the oldest QUEUED of every
/// wallet, `waiting` being lowest first as the view keeps it.
pub(super) fn asked(waiting: &[u64]) -> &[u64] {
    waiting.get(..QUEUED).unwrap_or(waiting)
}

/// Holds the tree of `s` to its pool: root and count, and the leaf of each
/// of the oldest QUEUED waiting payments.
pub(super) fn held(chain: &mut dyn Chain, s: &Session) -> Result<(), String> {
    let (pool, view) = (s.pool().address, s.parts().1);
    let (count, root) = (view.tree().count(), view.tree().root());
    if word(chain, &pool, "root(uint256)", Some(count))? != root {
        return Err(String::from(HIDDEN));
    }
    if word(chain, &pool, "count()", None)? != count_word(count) {
        return Err(String::from(MOVED));
    }
    for &i in asked(&view.waiting()) {
        let leaf = view.window(&[i]).map(|w| w[0]).ok_or(HIDDEN)?;
        if word(chain, &pool, "queued(uint256)", Some(i))? != leaf {
            return Err(String::from(HIDDEN));
        }
    }
    Ok(())
}

/// held, and a tree the pool does not hold is forgotten: the logs it was
/// built from are behind the cursor and are never read again, so only a
/// read from the deployment can build the tree the pool holds.
pub(super) fn held_or_forget(chain: &mut dyn Chain, s: &mut Session) -> Result<(), String> {
    let r = held(chain, s);
    if r.as_ref().is_err_and(|e| e == HIDDEN) {
        s.forget();
    }
    r
}

#[cfg(test)]
#[path = "pool_anchor_test.rs"]
mod tests;
