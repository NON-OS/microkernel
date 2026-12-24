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
//! The keys that stand for the toolbar's buttons, wherever the keyboard is.

use nonos_app_skeleton::{EventOutcome, InputEvent};

use crate::browser::shell::Shell;
use crate::browser::state::State;
use crate::browser::ui::toolbar_key::{forget_key, toolbar_part};

use super::on_toolbar::toolbar_act;

/* A key-down that stands for a toolbar button does what a press on it
 * does, wherever the keyboard is, so the toolbar needs no pointer. */
pub fn toolbar_key(
    state: &mut State,
    shell: &mut Shell,
    event: &InputEvent,
) -> Option<EventOutcome> {
    if !event.is_key_down() {
        return None;
    }
    if forget_key(event.code, event.flags) {
        super::forget_site::forget(state);
        return Some(EventOutcome::Repaint);
    }
    let part = toolbar_part(event.code, event.flags)?;
    Some(toolbar_act(state, shell, part))
}
