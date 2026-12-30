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

//! No route to the relays: the core reports a relay it could not reach,
//! which on NØNOS is the anonymity network not carrying the stream (Tor or
//! Nym not up yet, or no exit for its port). The window says so in words and
//! keeps the chats; the core retries by itself, and anything that crossed a
//! relay since ends the state.

use super::state::Model;

/// What the header says while there is no route.
pub const NO_ROUTE: &str =
    "no SimpleX relay reached yet: the network route or the relay is not answering, which \
     can take a few minutes after start; messages go once one is reached, and if it stays, check \
     the network in Settings";

/// The faults of a relay the core could not reach, under `errorAgent BROKER`.
const UNREACHED: [&str; 5] = ["NETWORK", "HOST", "TIMEOUT", "TRANSPORT", "NO_SERVICE"];

/// Whether the error's words say a relay could not be reached.
pub fn no_route(words: &str) -> bool {
    words.strip_prefix("errorAgent BROKER ").is_some_and(|fault| UNREACHED.contains(&fault.trim()))
}

impl Model {
    /// Something crossed a relay: there is a route again.
    pub(super) fn routed(&mut self) {
        if core::mem::take(&mut self.route_down) && self.notice == NO_ROUTE {
            self.notice.clear();
        }
    }
}
