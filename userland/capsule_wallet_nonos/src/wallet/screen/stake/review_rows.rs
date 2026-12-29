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

//! What the staking review says, read off the draft the hold signs.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::wallet::act::Purpose;
use crate::wallet::screen::receive_address::checksummed_text;
use crate::wallet::screen::side::cost::most;
use crate::wallet::screen::side::pinned::Pinned;
use crate::wallet::screen::side::review_box::{seen, way, Row};
use crate::wallet::send::exact::exact_text;
use crate::wallet::send::{fee_text, Draft, ASSET_NOX};
use crate::wallet::state::State;

fn nox(d: &Draft) -> String {
    format!("{} NOX", exact_text(d.amount, crate::wallet::nox::NOX_DECIMALS))
}

fn what(d: &Draft) -> &'static str {
    match d.purpose {
        Purpose::Approve => "lets staking take the amount",
        Purpose::Unstake => "closes the position",
        _ => "stakes the amount",
    }
}

/// The amount, the contract it goes to and the most it can cost. Letting
/// staking take NOX, and closing a position, cost their fee alone.
pub(super) fn pinned(d: &Draft, position: u64) -> Pinned {
    let (amount, moved) = match d.purpose {
        Purpose::Unstake => (format!("Position {position}"), 0),
        Purpose::Approve => (nox(d), 0),
        _ => (nox(d), d.amount),
    };
    Pinned {
        amount,
        to: checksummed_text(&d.to),
        most: most(ASSET_NOX, moved, d.fee_cap_wei()),
        dear: None,
    }
}

pub(super) fn rows(state: &State, d: &Draft) -> Vec<Row> {
    let row = |name, value: String, mono| Row { name, value, mono };
    let mut out = Vec::from([
        way(d.chain_id, state.net.link.route.map_or("no route", |r| r.label())),
        row("Transaction", String::from(what(d)), false),
        row("From", checksummed_text(&state.acct.address), true),
    ]);
    out.extend(seen("this account, the amount and when", "nothing"));
    out.push(row("Network fee, at most", fee_text(d.fee_cap_wei()), true));
    out.push(row("Gas limit and nonce", format!("{} and {}", d.gas, d.nonce), true));
    out
}
