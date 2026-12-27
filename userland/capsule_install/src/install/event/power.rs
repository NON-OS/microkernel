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

//! The Power key, full screen, where no desktop runs to ask: it puts up the
//! question, which Enter answers with the wiped power-off and Esc takes
//! down. While the disk is written or read back it asks nothing, and the
//! warning says why. A windowed installer leaves the key to the desktop.

use nonos_app_skeleton::{EventOutcome, KEY_ENTER, KEY_ESC, KEY_POWER};
use nonos_libc::power_off;

use crate::install::full::active;
use crate::install::state::{Screen, State};

/// Whether the disk is being written or read back.
pub fn busy(state: &State) -> bool {
    matches!(state.screen, Screen::Writing | Screen::Verifying)
}

/// A key the question or the Power key takes, or None for the screen's own.
pub fn on_power_key(state: &mut State, code: u32) -> Option<EventOutcome> {
    if state.asking_off {
        return Some(match code {
            KEY_ENTER => {
                state.asking_off = false;
                // A power-off that runs never returns: anything back is a refusal.
                let rc = power_off();
                state.notice = Some(alloc::format!("power-off refused ({rc})"));
                EventOutcome::Repaint
            }
            KEY_ESC => {
                state.asking_off = false;
                EventOutcome::Repaint
            }
            _ => EventOutcome::Idle,
        });
    }
    if code != KEY_POWER || !active() {
        return None;
    }
    if busy(state) {
        state.off_refused = true;
    } else {
        state.asking_off = true;
    }
    Some(EventOutcome::Repaint)
}
