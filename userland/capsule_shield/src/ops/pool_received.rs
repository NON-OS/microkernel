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

//! What reached the open account of the pool, for the history the wallet
//! keeps: read only, bounded, answered at once from what the last read
//! kept. No memo, no key, and nothing of a note that is not the account's.

use shield_pool_wallet::Session;
use shield_wire::{hex, Values};

use super::Answer;

/// The values of `session` once a read was made: one `got` a note, oldest
/// first, and `older`, how many before those are not kept.
pub(super) fn values(session: &Session) -> Values {
    let (notes, older) = session.received();
    let mut v = Values::new();
    v.put("read_to", &session.read_to().to_string()).put("older", &older.to_string());
    for n in notes {
        let unit = super::pool_units::known(&n.asset).map(|u| u.to_string()).unwrap_or_default();
        let way = if n.public { "public" } else { "private" };
        v.put("got", &format!("{}|{}|{unit}|{}|{way}|{}", hex(&n.asset), n.units, n.block, n.leaf));
    }
    v
}

/// Answered at once; `open=0` while no account is open, and no `read_to`
/// before the first read.
pub fn pool_received() -> Answer {
    let mut v = Values::new();
    let Some(kept) = super::pool_session::received()? else {
        v.put("open", "0");
        return Ok(v);
    };
    v.put("open", "1");
    kept.lines().filter_map(|l| l.split_once('=')).for_each(|(k, val)| {
        v.put(k, val);
    });
    Ok(v)
}

#[cfg(test)]
#[path = "pool_received_test.rs"]
mod tests;
