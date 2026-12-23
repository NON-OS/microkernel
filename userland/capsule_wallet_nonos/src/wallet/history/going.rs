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

//! A signed transaction written down before it goes: its row stands on the
//! disk as Sending, under its own hash, before the first byte leaves, so a
//! power cut at any later moment leaves a row the chain is asked about.

use super::disk::keep;
use crate::wallet::send::sent::{Sent, Word};
use crate::wallet::state::State;

pub const UNWRITTEN: &str = "The disk did not take the row for this in your history, so \
     nothing was sent. Sign it again to send it without a row on the disk.";

/// Note `sent` down as Sending, `publisher` when that screen signed it.
/// False when the disk did not take it: nothing may go out, and the person
/// is told. The same one signed again after that goes all the same.
pub fn going(state: &mut State, sent: Sent, publisher: bool) -> bool {
    let before = state.broadcast.sent.clone();
    let sent = Sent { word: Word::Sending, ..sent };
    if publisher {
        state.broadcast.sent.record_publisher(sent);
    } else {
        state.broadcast.sent.record(sent);
    }
    let what = (sent.did.act, sent.did.asset, sent.did.amount, sent.did.to);
    let told = state.history.told.take() == Some(what);
    if keep(state) || told {
        return true;
    }
    state.history.told = Some(what);
    state.broadcast.sent = before;
    state.failure = Some(UNWRITTEN);
    false
}

/// Its broadcast ended: what the node said, or None when it did not go.
pub fn ended(state: &mut State, hash: &[u8; 32], word: Option<Word>) {
    if state.broadcast.sent.answered(hash, word) {
        keep(state);
    }
}
