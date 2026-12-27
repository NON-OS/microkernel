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

//! Which key does what, on which screen. Escape always steps back, and
//! closes the window from the first screen or the last; while a disk is
//! being written no key does anything, because there is nothing safe a key
//! could do to a half-written disk except wait.

use super::after::on_after_key;
use super::cancel::{cancel, stoppable};
use super::confirm::on_confirm_key;
use super::owner::on_owner_key;
use super::power::on_power_key;
use super::start::on_start_key;
use crate::install::job::{prepare, prepare_removal};
use crate::install::state::{Screen, State};
use crate::install::survey::look;
use nonos_app_skeleton::{
    EventOutcome, InputEvent, InputKind, KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_UP,
};

/* R on the disks screen looks at the disks again. */
const KEY_LOOK_AGAIN: u32 = b'r' as u32;
const KEY_LOOK_AGAIN_CAPS: u32 = b'R' as u32;
/* X on a disk that holds NØNOS asks to remove it. */
const KEY_REMOVE: u32 = b'x' as u32;
const KEY_REMOVE_CAPS: u32 = b'X' as u32;

pub fn on_event(state: &mut State, e: InputEvent) -> EventOutcome {
    if e.kind != InputKind::KeyDown {
        return EventOutcome::Idle;
    }
    if let Some(done) = on_power_key(state, e.code) {
        return done;
    }
    match state.screen {
        Screen::Welcome | Screen::Proofs => on_start_key(state, e.code),
        Screen::Disks => match e.code {
            KEY_ESC => back(state, Screen::Proofs),
            KEY_UP if state.selected > 0 => {
                state.selected -= 1;
                EventOutcome::Repaint
            }
            KEY_DOWN if state.selected + 1 < state.disks.len() => {
                state.selected += 1;
                EventOutcome::Repaint
            }
            KEY_LOOK_AGAIN | KEY_LOOK_AGAIN_CAPS => {
                look(state);
                EventOutcome::Repaint
            }
            KEY_ENTER if state.selected_disk().is_some_and(|d| d.device.is_some()) => {
                state.typed.clear();
                prepare(state);
                state.screen = Screen::Confirm;
                EventOutcome::Repaint
            }
            KEY_REMOVE | KEY_REMOVE_CAPS if state.offers_removal() => {
                state.typed.clear();
                prepare_removal(state);
                state.screen = Screen::Confirm;
                EventOutcome::Repaint
            }
            _ => EventOutcome::Idle,
        },
        Screen::Confirm => on_confirm_key(state, e.code),
        Screen::Writing if e.code == KEY_ESC && stoppable(state) => cancel(state),
        Screen::Writing | Screen::Verifying => EventOutcome::Idle,
        Screen::Owner => on_owner_key(state, e.code),
        Screen::Done | Screen::Failed => on_after_key(state, e.code),
    }
}

pub(super) fn back(state: &mut State, to: Screen) -> EventOutcome {
    state.screen = to;
    EventOutcome::Repaint
}
