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

//! Giving up on a link and everything it was carrying.

use crate::path::guard_pick::died_young;
use crate::trace;

use super::state::Manager;

/// Drop the link and every circuit on it, keeping the guard. A stream whose
/// onion service is still being looked up waits for the next link.
pub fn lost(state: &mut Manager) {
    state.link = None;
    state.circuits.clear();
    let waiting = super::onion::link_gone(state);
    state.streams.retain(|s| waiting.contains(&s.id));
    trace::say(b"link lost, circuits dropped");
}

/// The guard's own link broke: count it against the guard when it broke young.
pub(super) fn charge_guard(state: &mut Manager, now: u64) {
    if let Some(guard) = state.guard.as_mut() {
        if died_young(guard.tried_at, now) {
            guard.failures = guard.failures.saturating_add(1);
            trace::say(b"guard dropped a young link");
        }
    }
}
