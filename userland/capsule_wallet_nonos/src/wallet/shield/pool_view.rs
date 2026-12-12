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
//! What the Shield says the pool account holds (OP_POOL_STATE and the
//! result of OP_POOL_SYNC): per asset the spendable and pending units, the
//! notes and the base units of one unit, and the stake of the pool at the
//! EntryPoint. Pure, so the wallet proofs run it on the host.

use alloc::vec::Vec;

use shield_wire::{field, fields};

pub const NO_VIEW: &str = "The shield gave no reading of the pool.";

/// One asset of the account. Sums are in units of the pool.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holding {
    /// Twenty zero bytes for ETH.
    pub asset: [u8; 20],
    pub spendable: u64,
    pub pending: u64,
    pub notes: u32,
    /// Base units of the asset in one unit; None until the pool was asked.
    pub unit: Option<u128>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PoolView {
    /// The last block read; None before the first sync.
    pub read_to: Option<u64>,
    /// Payments waiting in the queue of the pool, for any account.
    pub waiting: u32,
    /// Wei the pool has staked at the EntryPoint; None when not read.
    pub stake: Option<u128>,
    pub held: Vec<Holding>,
}

/// A 0x address of twenty bytes, lower or upper case.
pub fn address(text: &str) -> Option<[u8; 20]> {
    let hex = text.strip_prefix("0x").filter(|h| h.len() == 40)?;
    let mut out = [0u8; 20];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(hex.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    Some(out)
}

fn holding(line: &str) -> Option<Holding> {
    let mut p = line.split('|');
    let (asset, spendable, pending) = (address(p.next()?)?, p.next()?, p.next()?);
    let (notes, unit) = (p.next()?, p.next()?);
    let unit = if unit.is_empty() { None } else { Some(unit.parse().ok().filter(|u| *u > 0)?) };
    p.next().is_none().then_some(())?;
    let (spendable, pending) = (spendable.parse().ok()?, pending.parse().ok()?);
    Some(Holding { asset, spendable, pending, notes: notes.parse().ok()?, unit })
}

/// The view of an open account. A closed account, a garbled line or a
/// number that does not parse is refused whole: no balance is guessed.
pub fn view_from(body: &str) -> Result<PoolView, &'static str> {
    if field(body, "open") != Some("1") {
        return Err(NO_VIEW);
    }
    let number = |name| field(body, name).map(|t| t.parse::<u128>().map_err(|_| NO_VIEW));
    let read_to = number("read_to").transpose()?.map(|n| u64::try_from(n).map_err(|_| NO_VIEW));
    let waiting = number("waiting").transpose()?.unwrap_or(0);
    let held: Option<Vec<Holding>> = fields(body, "held").map(holding).collect();
    Ok(PoolView {
        read_to: read_to.transpose()?,
        waiting: u32::try_from(waiting).map_err(|_| NO_VIEW)?,
        stake: number("stake").transpose()?,
        held: held.ok_or(NO_VIEW)?,
    })
}

/// Whether a withdrawal may go as an operation through public bundlers:
/// only a pool known to hold a stake. Unknown counts as not staked.
pub fn bundlers_serve(view: &PoolView) -> bool {
    view.stake.is_some_and(|wei| wei > 0)
}
