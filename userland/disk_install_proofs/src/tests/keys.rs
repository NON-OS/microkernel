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

//! Keys typed into the confirm screen, one call per key as the router
//! hands them over.

use nonos_app_skeleton::{EventOutcome, KEY_ENTER};

use super::event::confirm::on_confirm_key;
use super::state::State;

pub fn keys(state: &mut State, text: &str) {
    for b in text.bytes() {
        on_confirm_key(state, b as u32);
    }
}

pub fn enter(state: &mut State) -> EventOutcome {
    on_confirm_key(state, KEY_ENTER)
}
