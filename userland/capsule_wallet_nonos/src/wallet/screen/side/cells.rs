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

//! The figures of the homes, from what was read and nothing else: a pool
//! holding as the pool's reading gave it, a public balance as the node
//! gave it, and words where neither has been read.

use alloc::string::String;

use super::table::Cell;
use crate::wallet::send::decimals;
use crate::wallet::shield::pool_amount::shown;
use crate::wallet::shield::pool_view::PoolView;

pub const NOT_READ: &str = "not read";

/// Spendable and waiting of `asset` (0 ETH, 1 NOX, 2 USDC) under the pool
/// account whose holdings are `view`, asset contract `contract`.
pub fn pool(view: Option<&PoolView>, contract: [u8; 20], asset: u8) -> [Cell; 2] {
    let Some(v) = view.filter(|v| v.read_to.is_some()) else {
        return [Cell::Words(NOT_READ), Cell::Words(NOT_READ)];
    };
    let Some(h) = v.held.iter().find(|h| h.asset == contract) else {
        return [Cell::Figure(String::from("0")), Cell::Figure(String::from("0"))];
    };
    let one = |units: u64| match h.unit.and_then(|u| shown(units, u, decimals(asset), 6)) {
        Some(t) => Cell::Figure(trimmed(t)),
        None => Cell::Words(NOT_READ),
    };
    [one(h.spendable), one(h.pending)]
}

/// A figure without the zeros that end its fraction: 0.003000 is 0.003,
/// and 0.000000 is 0.
pub fn trimmed(t: String) -> String {
    if !t.contains('.') {
        return t;
    }
    String::from(t.trim_end_matches('0').trim_end_matches('.'))
}

/// A public balance as amounts.rs formats it, the dash of an unread one
/// turned to words.
pub fn public(text: String) -> Cell {
    if text == crate::wallet::screen::amounts::UNREAD {
        Cell::Words(NOT_READ)
    } else {
        Cell::Figure(text)
    }
}

/// The figure a cell shows, None for words.
pub fn figure(c: &Cell) -> Option<&str> {
    match c {
        Cell::Figure(t) => Some(t),
        Cell::Words(_) => None,
    }
}

/// Wei as ETH to six places, the way a fee is read: 310000000000000 is
/// 0.000310.
pub fn eth6(wei: u128) -> String {
    const ONE: u128 = 1_000_000_000_000_000_000;
    alloc::format!("{}.{:06}", wei / ONE, (wei % ONE) / (ONE / 1_000_000))
}
