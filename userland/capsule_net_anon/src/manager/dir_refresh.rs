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

//! A refresh joining a newer consensus.

use crate::path::{draw_path, short_of};
use crate::trace;

use super::dir_join::no_path;
use super::dir_ready::drew_a_path;
use super::refresh_rule::{refresh_join, RefreshJoin};
use super::relays::join;
use super::state::{Bootstrap, Manager};

/// One batch of a refresh: the relays in hand serve until the new set is
/// whole and draws a path, and then it replaces them in one step.
pub(super) fn refresh(state: &mut Manager, last: bool, now: u64) {
    let Some(next) = state.next.clone() else {
        state.bootstrap = Bootstrap::Anchored;
        return;
    };
    let (joined, ports) = join(&state.entries, &state.micro);
    match refresh_join(last, draw_path(&joined, &next.weights).is_some()) {
        RefreshJoin::Keep => {}
        RefreshJoin::Swap => {
            trace::say_two(b"directory refreshed", joined.len() as u64, state.entries.len() as u64);
            (state.relays, state.exits.ports) = (joined, ports);
            state.weights = next.weights;
            state.valid_after = next.valid_after;
            state.fresh_until = next.fresh_until;
            state.srv_current = next.srv_current;
            state.srv_previous = next.srv_previous;
            state.valid_until = next.valid_until;
            state.consensus_signatures = next.signatures;
            state.next = None;
            state.refreshing = false;
            drew_a_path(state, now);
            state.bootstrap = Bootstrap::Ready;
        }
        RefreshJoin::Refetch => {
            trace::say(b"refreshed consensus draws no path; the old one serves meanwhile");
            no_path(state, short_of(&joined, &next.weights), now);
            state.next = None;
        }
    }
}
