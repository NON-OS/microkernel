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

//! What Notes says of the pool's reading: the notes of an asset, and the
//! lines under the table.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::cells::NOT_READ;
use super::table::Cell;
use crate::wallet::shield::pool_call::contract;
use crate::wallet::shield::pool_view::bundlers_serve;
use crate::wallet::state::agree::{seen, words};
use crate::wallet::state::State;

pub fn notes_of(state: &State, a: u8) -> Cell {
    match state.shield_ui.pool.as_ref().filter(|v| v.read_to.is_some()) {
        None => Cell::Words(NOT_READ),
        Some(v) => {
            let n = v.held.iter().find(|h| h.asset == contract(a)).map_or(0, |h| h.notes);
            Cell::Figure(format!("{n}"))
        }
    }
}

/// How many payments, of anyone, wait to be inserted into the pool.
pub fn queue(waiting: u32) -> String {
    match waiting {
        0 => String::from("No payment is waiting in the pool."),
        1 => String::from("1 payment is waiting in the pool."),
        n => format!("{n} payments are waiting in the pool."),
    }
}

/// What the reading says beyond the figures, a line each.
pub fn facts(state: &State) -> Vec<String> {
    let Some(v) = &state.shield_ui.pool else {
        return alloc::vec![String::from("The pool has not been read yet.")];
    };
    let mut out = Vec::new();
    if let Some(block) = v.read_to {
        let seen = words(seen(true, state.agree.pool, state.agree.split.is_some()));
        out.push(format!(
            "Read to block {}. {seen}",
            crate::wallet::net::last_read::grouped(block)
        ));
    }
    out.push(queue(v.waiting));
    let by = if bundlers_serve(v) { "this account or a bundler" } else { "this account" };
    out.push(format!("Withdrawals are sent by {by}."));
    out
}
