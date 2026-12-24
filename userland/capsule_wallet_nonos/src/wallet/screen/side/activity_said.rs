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

//! What Activity says of the list itself: whether this computer keeps it,
//! what is wrong with the one on the disk, what was dropped, and what can
//! never be in it.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::wallet::history::{reading, Kept};
use crate::wallet::look::shapes::Style;
use crate::wallet::net::last_read::grouped;
use crate::wallet::state::side::Side;
use crate::wallet::state::State;

pub const NONE: &str = "Nothing is listed for this account yet.";
pub const FORGET: &str = "Forget the history";
pub const ALONE: &str = "The history on this computer";
/// By `book::Amiss`: older, missing, broken.
pub const AMISS: [&str; 3] = [
    "The one on the disk is an older copy than the last one written here, so it is not \
     shown. The list starts again from now.",
    "The one written here is no longer on the disk. The list starts again from now.",
    "The one on the disk was changed or is another wallet's, so it is not shown. The list \
     starts again from now.",
];
pub const LIMIT: &str = "Token payments can be read back from the chain, as one node lists them. \
    ETH you received, and ETH sent before a restore, cannot.";
const WHAT: &str = "What this account sent and received.";
const PRIVATE: &str = "What this account sent and received, and what the Private side's own \
    account sent to the pool.";

/// The lines under the title: what the list is, and where it is kept.
pub fn lead(state: &State) -> String {
    let kept = match (state.vault.saved, state.history.kept) {
        (false, _) => "This wallet is in memory only, and so is the list.",
        (_, Kept::Nothing) => "This computer keeps nothing, so the list ends when it is off.",
        (_, Kept::Failed) => {
            "The disk did not take the last change: it is tried again with the next one."
        }
        _ => "It is sealed on this computer, and only this wallet opens it.",
    };
    let what = if state.side == Side::Private { PRIVATE } else { WHAT };
    format!("{what} {kept}")
}

/// What the list had to leave out.
pub fn dropped(state: &State) -> Vec<String> {
    let gone = state.history.dropped.saturating_add(state.broadcast.sent.dropped);
    let mut out = Vec::new();
    if gone > 0 {
        out.push(format!("{gone} older rows were dropped to keep the list at its size."));
    }
    if state.history.unlisted > 0 {
        let n = state.history.unlisted;
        out.push(format!("{n} older arrivals in the pool are not listed."));
    }
    out
}

/// The button that reads token payments from the chain, or stops it.
pub fn chain_button(state: &State) -> (&'static str, Style) {
    let at = usize::from(crate::wallet::chain::picked());
    let ready = state.acct.address_ready && state.net.last_read[at].is_some();
    match (reading::on(state), reading::span(state)) {
        (true, _) => ("Stop reading", Style::Plain),
        (_, _) if !ready => ("Read token payments", Style::Off),
        (_, None) => ("Read token payments", Style::Plain),
        (_, Some(_)) => ("Read more payments", Style::Plain),
    }
}

/// How far back the token payments were read, and why it stopped.
pub fn read_back(state: &State) -> Option<String> {
    let read = reading::span(state)
        .map(|s| format!("Token payments read back to block {}.", grouped(s.low)));
    let now = match (reading::on(state), state.history.said) {
        (true, _) => Some("Reading further back now."),
        (_, said) => said,
    };
    match (read, now) {
        (Some(r), Some(n)) => Some(format!("{r} {n}")),
        (Some(r), None) => Some(r),
        (None, Some(n)) => Some(String::from(n)),
        (None, None) => None,
    }
}
