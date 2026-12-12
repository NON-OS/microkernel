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
//! What the Shield answers for a deposit or a spend of the pool
//! (OP_POOL_DEPOSIT, OP_POOL_SPEND): the calls the account sends, each named
//! by its target, its wei and the length of its data, and the pieces of that
//! data (OP_POOL_CALL). Pure, so the wallet proofs run it on the host.

use alloc::vec::Vec;

use shield_wire::{field, fields, unhex};

use super::pool_view::address;

pub const NO_PLAN: &str = "The shield gave no call to send, so nothing was signed.";
/// The most calldata one call may carry: a settlement is some 56 kB.
pub const DATA_MAX: usize = 96 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallHead {
    pub to: [u8; 20],
    pub wei: u128,
    pub len: usize,
}

fn head(line: &str) -> Option<CallHead> {
    let mut p = line.split('|');
    let (to, wei, len) = (address(p.next()?)?, p.next()?, p.next()?);
    p.next().is_none().then_some(())?;
    let len = len.parse().ok().filter(|n| (4..=DATA_MAX).contains(n))?;
    Some(CallHead { to, wei: wei.parse().ok()?, len })
}

/// The calls of a done job, in the order they are sent: one or two.
pub fn calls_from(body: &str) -> Result<Vec<CallHead>, &'static str> {
    let calls: Option<Vec<CallHead>> = fields(body, "call").map(head).collect();
    calls.filter(|c| (1..=2).contains(&c.len())).ok_or(NO_PLAN)
}

/// What a deposit costs in base units of the asset: the amount, no fee.
pub fn cost_from(body: &str) -> Result<u128, &'static str> {
    field(body, "cost").and_then(|c| c.parse().ok()).filter(|c| *c > 0).ok_or(NO_PLAN)
}

/// Add one piece to `data`, the bytes of a call of `len`, and say how many
/// are left. A piece that is empty, odd, not hex, too long, or whose `left`
/// is not what remains of `len` is refused and `data` is left as it was.
pub fn piece_into(data: &mut Vec<u8>, len: usize, body: &str) -> Result<usize, &'static str> {
    let piece = field(body, "data").and_then(unhex).ok_or(NO_PLAN)?;
    let left: usize = field(body, "left").and_then(|l| l.parse().ok()).ok_or(NO_PLAN)?;
    if piece.is_empty() || data.len() + piece.len() + left != len {
        return Err(NO_PLAN);
    }
    data.extend(piece);
    Ok(left)
}
