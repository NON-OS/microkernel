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

//! The keys of the page a network that wants a sign-in is explained on
//! (ui/sign_in_page.rs): S on the Network page opens it when the network
//! wants one and no text field has the keyboard, and while it is open
//! Escape, Enter and Space close it and no other key reaches the page
//! under it.

use nonos_app_skeleton::{EventOutcome, KEY_ENTER, KEY_ESC};

use crate::settings::state::State;
use crate::settings::ui::sign_in_page::{can_open, open};

const KEY_SPACE: u32 = 0x20;

/// What `code` does to the page, or `None` when the page has no part in it.
pub(super) fn sign_in_key(state: &mut State, code: u32) -> Option<EventOutcome> {
    if state.wifi_diag.sign_in_open {
        if matches!(code, KEY_ESC | KEY_ENTER | KEY_SPACE) {
            state.wifi_diag.sign_in_open = false;
            return Some(EventOutcome::Repaint);
        }
        return Some(EventOutcome::Idle);
    }
    if matches!(code, 0x53 | 0x73) && !typing(state) && can_open(state) {
        open(state);
        return Some(EventOutcome::Repaint);
    }
    None
}

/// Whether a text field has the keyboard: the search box, a value being
/// edited or the Wi-Fi passphrase. Letters then belong to the field.
fn typing(state: &State) -> bool {
    state.search.focused || state.editing || state.wifi_pass.active
}
