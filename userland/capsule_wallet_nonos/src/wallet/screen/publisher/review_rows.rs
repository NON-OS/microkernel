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

//! What a publisher's review says (intent::page::rows), every value whole:
//! a long run is grouped by eight and broken over lines, never cut.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_nox_config::address;

use crate::wallet::etna::groups::{grouped, RUN};
use crate::wallet::intent::{decode, max_cost, IntentStep, Publisher, Rows};
use crate::wallet::publish::sending::Sending;
use crate::wallet::screen::side::cost::most;
use crate::wallet::screen::side::pinned::Pinned;
use crate::wallet::screen::side::review_box::Row;
use crate::wallet::send::exact::exact_text;
use crate::wallet::send::ASSET_NOX;

/* The rows of a transaction that stand over the buttons instead. */
const STANDS: &str = "contract";

fn spaced(v: &str) -> String {
    let long = |w: &str| w.starts_with("0x") && w.len() > 2 * RUN;
    let words =
        v.split(' ').map(|w| if long(w) { String::from(grouped(w).as_str()) } else { w.into() });
    words.collect::<Vec<String>>().join(" ")
}

/// A row with every letter of `value`.
pub fn whole(name: &'static str, value: &str) -> Row {
    Row { name, value: spaced(value), mono: true }
}

pub fn rows(page: &Rows) -> Vec<Row> {
    page.iter().filter(|(n, _)| *n != STANDS).map(|(n, v)| whole(n, v)).collect()
}

/// The NOX the call read back from the bytes signed moves, the contract it
/// goes to and the most it can cost; None when it does not read back.
pub fn pinned(s: &Sending, page: &Rows) -> Option<Pinned> {
    let IntentStep::Review { quote } = s.step else { return None };
    let at = |c| address(s.send.chain_id, c).ok();
    let nox = |v| exact_text(v, crate::wallet::nox::NOX_DECIMALS);
    let (amount, moved) = match decode(s.send.kind, &s.send.calldata, at)? {
        Publisher::Approve { amount, .. } => (format!("{} NOX allowed, none sent", nox(amount)), 0),
        Publisher::Bond { amount, .. } | Publisher::Register { amount, .. } => {
            (format!("{} NOX", nox(amount)), amount)
        }
        _ => (String::from("nothing is sent"), 0),
    };
    let to = page.iter().find(|(n, _)| *n == STANDS)?.1.clone();
    Some(Pinned { amount, to, most: most(ASSET_NOX, moved, max_cost(&quote)), dear: None })
}
