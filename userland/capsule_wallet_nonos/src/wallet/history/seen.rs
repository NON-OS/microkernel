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

//! A row the wallet did not make itself: what arrived in the pool for it,
//! or a token payment read from the chain. Pure.

use alloc::vec::Vec;

/// The most such rows kept, the newest.
pub const SEEN_MAX: usize = 96;
/// Seconds from one block to the next on both networks: a row is dated by
/// its block, and the screen says "about".
const BLOCK_S: u64 = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    /// Arrived in the pool, at this leaf of its tree: paid in public, or by
    /// a private payment, of which the payer is not known.
    PoolPublic(u64),
    PoolPrivate(u64),
    /// A token payment on the chain, and the other side of it.
    TokenIn([u8; 20]),
    TokenOut([u8; 20]),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Seen {
    pub chain: u64,
    /// The account it belongs to.
    pub me: [u8; 20],
    pub way: Way,
    /// The coin, as the send screen numbers assets, and its base units.
    pub asset: u8,
    pub amount: u128,
    pub block: u64,
    /// Unix seconds worked out from the block; 0 when the clock was unset.
    pub at_s: u64,
    /// The transaction, where the chain names it; zero for the pool.
    pub hash: [u8; 32],
}

/// When `block` was made, from the newest block `head` read at `now_s`.
pub fn dated(block: u64, head: u64, now_s: u64) -> u64 {
    match now_s {
        0 => 0,
        _ => now_s.saturating_sub(head.saturating_sub(block).saturating_mul(BLOCK_S)),
    }
}

impl Seen {
    /// Whether `other` is the same arrival: the same leaf of the same pool.
    /// A leaf never moves, so a second reading of it takes the first's place.
    fn leaf(&self) -> Option<(u64, [u8; 20], u64)> {
        match self.way {
            Way::PoolPublic(l) | Way::PoolPrivate(l) => Some((self.chain, self.me, l)),
            _ => None,
        }
    }
}

/// Add `rows` to `list`, a leaf read again in place of itself, and keep the
/// newest `SEEN_MAX` by block time; how many older ones were dropped.
pub fn merge(list: &mut Vec<Seen>, rows: &[Seen]) -> u32 {
    for row in rows {
        match list.iter_mut().find(|s| s.leaf().is_some() && s.leaf() == row.leaf()) {
            /* The date it was first given stands. */
            Some(old) if old.at_s != 0 => *old = Seen { at_s: old.at_s, ..*row },
            Some(old) => *old = *row,
            None => list.push(*row),
        }
    }
    list.sort_by_key(|s| (s.at_s, s.block));
    let over = list.len().saturating_sub(SEEN_MAX);
    list.drain(..over);
    over as u32
}
