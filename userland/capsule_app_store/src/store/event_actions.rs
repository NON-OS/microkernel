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

//! The keys that do something rather than move somewhere.

use nonos_app_skeleton::{EventOutcome, KEY_ENTER};

use super::install;
use super::state::State;

const KEY_D: u32 = b'd' as u32;
const KEY_O: u32 = b'o' as u32;
const KEY_R: u32 = b'r' as u32;
const KEY_T: u32 = b't' as u32;
const KEY_U: u32 = b'u' as u32;
const KEY_W: u32 = b'w' as u32;

pub(super) fn act(state: &mut State, code: u32) -> EventOutcome {
    let changed = match code {
        // One key does the next sensible thing: install, wait, or open.
        KEY_ENTER => {
            state.asked = super::install_primary::primary(state);
            true
        }
        /*
         * Whether the program may start is not this window's answer: the
         * kernel queues the run, and the exec gate checks the trailer the
         * machine minted at install under the consent given in setup.
         */
        KEY_O => {
            state.asked = Some(install::open(state));
            true
        }
        // Uninstall: what the install put down goes; the pane follows it.
        KEY_U => {
            state.asked = Some(install::remove(state));
            true
        }
        // A direct download of a tier's model, for this install, by choice.
        KEY_D => {
            state.asked = Some(install::direct(state));
            true
        }
        // Write a review of the app selected, installed here.
        KEY_W => {
            state.asked = state.open_draft();
            true
        }
        // Stop trusting the developer key of the listing selected.
        KEY_T => {
            state.asked = Some(state.ask_untrust());
            true
        }
        KEY_R => {
            state.asked = None;
            state.refresh();
            true
        }
        _ => false,
    };
    match changed {
        true => EventOutcome::Repaint,
        false => EventOutcome::Idle,
    }
}
