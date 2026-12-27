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

//! After the install: restart, close, or go back and pick another disk.
//! Restart is asked of capsule_power, which lets the installers reboot and
//! wipes as a power-off does; this capsule holds no Admin (S-14). Going back looks at the disks again:
//! a stopped write can follow a driver that went away, and the list it
//! left is not the machine any more.

use nonos_app_skeleton::{EventOutcome, KEY_ENTER, KEY_ESC};
use nonos_libc::power_restart;

use super::router::back;
use crate::install::full::active;
use crate::install::state::{Screen, State};
use crate::install::survey::look;

pub fn on_after_key(state: &mut State, code: u32) -> EventOutcome {
    match state.screen {
        Screen::Done => match code {
            /* Full screen, nothing runs after this but the new disk, until a
             * restart was refused: then leaving is the way on. */
            KEY_ESC if active() && !state.restart_refused => EventOutcome::Idle,
            KEY_ESC => EventOutcome::Close,
            KEY_ENTER => {
                // A restart that runs never returns: anything back is a refusal.
                let rc = power_restart();
                state.notice = Some(alloc::format!(
                    "restart refused ({rc}); Esc leaves, and the desktop can power off"
                ));
                state.restart_refused = true;
                EventOutcome::Repaint
            }
            _ => EventOutcome::Idle,
        },
        _ => match code {
            KEY_ESC => EventOutcome::Close,
            KEY_ENTER => {
                look(state);
                back(state, Screen::Disks)
            }
            _ => EventOutcome::Idle,
        },
    }
}
