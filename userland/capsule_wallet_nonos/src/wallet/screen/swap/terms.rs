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

/*
 * Every term of the trade, open rather than folded away: the rate, how far
 * the trade moves the price, the minimum the chain will enforce, slippage,
 * the network fee and the route. A price impact large enough to hurt is
 * written out as a warning, in words.
 */

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::screen::side::cost::figure;
use crate::wallet::screen::side::pinned::Pinned;
use crate::wallet::screen::side::review_box::Row;
use crate::wallet::send::dear::about;
use crate::wallet::state::State;
use crate::wallet::swap::{self, amount_text, scaled, token};

const HURTS: &str = "This trade moves the price a long way against itself. A smaller \
     amount would get a better rate.";
const ETH: &str = "ETH";

fn s(f: impl Fn(&mut [u8]) -> usize) -> String {
    let mut b = [0u8; 64];
    let n = f(&mut b);
    String::from(core::str::from_utf8(&b[..n]).unwrap_or(""))
}

/// The amount typed, empty while nothing is.
pub fn typed(state: &State) -> String {
    match state.swap.amount_in {
        0 => String::new(),
        _ => s(|b| amount_text(state, true, b)),
    }
}

/// What goes in, the account it comes back to and the most it can cost, once
/// the trade has a price. An allowance costs its fee alone.
pub fn pinned(state: &State) -> Option<Pinned> {
    let q = state.swap.quote;
    let t = token(state.swap.from);
    q.ready.then(|| {
        let moved = if super::click::allows(state) { 0 } else { scaled(state) };
        let fee = state.reads.fee_ready.then(|| about(q.gas, state.reads.fee_wei));
        Pinned {
            amount: format!("{} {}", typed(state), t.symbol),
            to: format!("{}, this account", checksummed_text(&state.acct.address)),
            most: match fee {
                Some(fee) => figure(t.symbol, t.symbol == ETH, u32::from(t.decimals), moved, fee),
                None => format!("{} {} and a fee not read yet", typed(state), t.symbol),
            },
        }
    })
}

/// The words over the terms when the trade moves the price too far.
pub fn warning(state: &State) -> Option<&'static str> {
    let bps = state.swap.quote.impact_bps;
    (swap::is_warning(bps) || swap::is_dangerous(bps)).then_some(HURTS)
}

/// What comes back, large, and the terms under it.
pub fn terms(state: &State) -> (String, Vec<Row>) {
    let q = state.swap.quote;
    let (from, to) = (token(state.swap.from), token(state.swap.to));
    let row = |name, value| Row { name, value, mono: true };
    let rows = Vec::from([
        row("Rate", s(|b| swap::rate_text(state, b))),
        row("Price impact", s(|b| swap::bps_text(q.impact_bps, b))),
        row("Minimum received", s(|b| swap::min_out_text(state, b))),
        row("Slippage", s(|b| swap::slippage_text(state, b))),
        row("Network fee", s(|b| swap::gas_text(q.gas, b))),
        row("Route", s(|b| swap::route_text(from, to, b))),
    ]);
    (format!("{} {}", s(|b| amount_text(state, false, b)), to.symbol), rows)
}
