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

//! A call of the pool that went out and is not said to be done yet: what the
//! network has said of it so far, so the form it came from does not stand
//! there as if nothing had been sent.

use alloc::format;
use alloc::string::String;

use crate::wallet::act::Purpose;
use crate::wallet::net::last_read::grouped;
use crate::wallet::send::sent::{Fate, CONFIRMATIONS};
use crate::wallet::state::State;

/// The head and the words for the call on its way, or None when none is.
pub fn on_way(state: &State) -> Option<(&'static str, String)> {
    let sent = &state.broadcast;
    let held = !state.shield_ui.flow.calls.is_empty() && sent.purpose == Purpose::Shield;
    if !held || !crate::wallet::send::awaiting(state) {
        return None;
    }
    let fate = sent.sent.get(&sent.hash).map(|s| s.fate);
    Some(match fate {
        Some(Fate::InBlock { block, ok: true }) => (
            "Sent, being confirmed",
            format!(
                "In block {}. It is done once {CONFIRMATIONS} blocks hold it, which takes \
                 Ethereum about two and a half minutes.",
                grouped(block)
            ),
        ),
        Some(Fate::InBlock { block, ok: false }) => (
            "Reverted",
            format!(
                "In block {}, and the pool did not take it. Only the fee was spent.",
                grouped(block)
            ),
        ),
        _ if sent.unknown => (
            "Sent, not answered",
            String::from(
                "The network broke off before saying whether it took this. It is not sent \
                 again; this watches for it to land in a block.",
            ),
        ),
        _ => ("Sent", String::from("Waiting for the network to put it in a block.")),
    })
}
