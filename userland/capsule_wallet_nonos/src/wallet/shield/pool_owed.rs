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

//! What the pool keeps for accounts that refused a payout, as the shield
//! read it from two hosts (OP_POOL_OWED). A list is taken whole or not at
//! all: a line that does not parse could be the one that is owed. Pure.

use alloc::string::String;
use alloc::vec::Vec;

use shield_wire::{field, fields};

use super::pool_view::address;

pub const NO_LIST: &str = "The shield gave no whole answer.";

/// One payout kept: for whom, the asset (zero is ETH) and its base units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Kept {
    pub to: [u8; 20],
    pub asset: [u8; 20],
    pub amount: u128,
}

/// The payouts read, and how many more the answer had no room for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Owed {
    pub list: Vec<Kept>,
    pub more: u32,
}

/// What became of the payout of a withdrawal that settled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Payout {
    /// The pool keeps nothing for that account in that asset.
    Taken,
    /// It keeps this much, in base units.
    Kept(u128),
    /// It was not read, or not listed whole.
    Unread,
}

/// What the wallet knows of the payouts the pool keeps.
#[derive(Debug, Default)]
pub struct OwedRead {
    /// None before the first reading and after one that failed.
    pub read: Option<Owed>,
    /// Why the last reading failed.
    pub failed: Option<String>,
    /// The withdrawal that settled last, until its payout is read.
    pub settled: Option<([u8; 20], [u8; 20])>,
}

fn kept(line: &str) -> Option<Kept> {
    let mut p = line.split('|');
    let (to, asset, amount) = (address(p.next()?)?, address(p.next()?)?, p.next()?);
    p.next().is_none().then_some(())?;
    Some(Kept { to, asset, amount: amount.parse().ok().filter(|a| *a > 0)? })
}

/// The answer of the job, refused whole when any of it does not parse.
pub fn owed_from(body: &str) -> Result<Owed, &'static str> {
    let asked = field(body, "asked").and_then(|n| n.parse::<u32>().ok()).filter(|n| *n > 0);
    let more = field(body, "more").and_then(|n| n.parse().ok());
    let list: Option<Vec<Kept>> = fields(body, "owed").map(kept).collect();
    match (asked, more, list) {
        (Some(_), Some(more), Some(list)) => Ok(Owed { list, more }),
        _ => Err(NO_LIST),
    }
}

impl OwedRead {
    /// What became of a payout of `asset` to `to`.
    pub fn payout(&self, to: &[u8; 20], asset: &[u8; 20]) -> Payout {
        let Some(o) = &self.read else { return Payout::Unread };
        match o.list.iter().find(|k| k.to == *to && k.asset == *asset) {
            Some(k) => Payout::Kept(k.amount),
            None if o.more > 0 => Payout::Unread,
            None => Payout::Taken,
        }
    }
}
