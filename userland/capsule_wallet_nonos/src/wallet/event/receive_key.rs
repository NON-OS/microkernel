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

//! The receive screen, as keys: Enter copies the address on show, P the
//! shielded pool address.

use nonos_app_skeleton::{EventOutcome, KEY_ENTER};

use crate::wallet::screen::hits::Press;
use crate::wallet::state::{State, VIEW_RECEIVE};

pub(super) fn key(state: &mut State, code: u32) -> Option<EventOutcome> {
    if state.view != VIEW_RECEIVE {
        return None;
    }
    if code == KEY_ENTER {
        return Some(super::etna_click_receive::receive(state, Press::Footer(0)));
    }
    if code != u32::from(b'p') && code != u32::from(b'P') {
        return None;
    }
    crate::wallet::shield::pool_address::copy_pool(state);
    Some(EventOutcome::Repaint)
}
