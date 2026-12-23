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

use crate::wallet::history::Kept;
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
pub const LIMIT: &str = "ETH that others send you shows in the balance, not here.";
const WHAT: &str = "What this account sent and received.";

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
    format!("{WHAT} {kept}")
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
