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

//! What arrived in the pool for the open account, from the shield's list
//! (OP_POOL_RECEIVED). Pure.

use alloc::vec::Vec;

use shield_wire::{field, fields};

use super::seen::{dated, Seen, Way};
use crate::wallet::shield::pool_view::address;

/// The answer read: the rows, and how many older ones the shield says it no
/// longer lists.
#[derive(Debug, PartialEq, Eq)]
pub struct Arrived {
    pub rows: Vec<Seen>,
    pub older: u32,
}

/// The rows of `body` for account `me` on `chain`. `coin` numbers a coin of
/// the pool. A row whose coin or unit is not known yet is left for a later
/// read; an answer that does not parse is refused whole.
pub fn arrived(
    body: &str,
    chain: u64,
    me: [u8; 20],
    now_s: u64,
    coin: impl Fn(&[u8; 20]) -> Option<u8>,
) -> Option<Arrived> {
    if field(body, "open") != Some("1") {
        return None;
    }
    let Some(head) = field(body, "read_to") else {
        return Some(Arrived { rows: Vec::new(), older: 0 });
    };
    let head: u64 = head.parse().ok()?;
    let older = field(body, "older")?.parse().ok()?;
    let mut rows = Vec::new();
    for line in fields(body, "got") {
        let p: Vec<&str> = line.split('|').collect();
        let [asset, units, unit, block, way, leaf] = p[..] else { return None };
        let (units, block): (u64, u64) = (units.parse().ok()?, block.parse().ok()?);
        let leaf: u64 = leaf.parse().ok()?;
        let way = match way {
            "public" => Way::PoolPublic(leaf),
            "private" => Way::PoolPrivate(leaf),
            _ => return None,
        };
        let asset = address(asset)?;
        if unit.is_empty() {
            continue;
        }
        let amount = u128::from(units).checked_mul(unit.parse().ok()?)?;
        let Some(asset) = coin(&asset) else { continue };
        let at_s = dated(block, head, now_s);
        rows.push(Seen { chain, me, way, asset, amount, block, at_s, hash: [0; 32] });
    }
    Some(Arrived { rows, older })
}
