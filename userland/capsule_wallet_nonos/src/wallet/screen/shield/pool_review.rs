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
/* Whether a form of the pool is free to be typed in: nothing proved,
 * signed or sent is under way for this wallet. */

use crate::wallet::state::State;

/// Nothing signed or sent is under way: the form can be typed in.
pub fn idle(state: &State) -> bool {
    state.shield_ui.waiting.is_none()
        && state.shield_ui.flow.calls.is_empty()
        && !crate::wallet::act::running(state)
}

/// Whether the fields of a pool form take the keyboard.
pub fn typing(state: &State) -> bool {
    crate::wallet::shield::pool_open::there() && !crate::wallet::shield::open::here() && idle(state)
}
