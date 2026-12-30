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

use nonos_app_skeleton::input::text::{text_char, typed_char};
use nonos_app_skeleton::{EventOutcome, InputEvent, InputKind};

use crate::wallet::state::State;

// Repaint only when a handler actually changed state; a click or key that hits
// nothing returns Idle and the dense screen is not re-rendered. This keeps the
// UI responsive: every stray click no longer forces a full 1280x800 repaint.
pub fn on_event(state: &mut State, event: InputEvent) -> EventOutcome {
    match event.kind {
        InputKind::KeyDown => {
            let ctrl = event.flags & nonos_app_skeleton::MOD_CTRL != 0;
            if ctrl && (event.code == b'v' as u32 || event.code == b'V' as u32) {
                if let Some(out) = crate::wallet::screen::shield::paste::paste(state) {
                    return out;
                }
                if let Some(out) = crate::wallet::screen::pay::key::paste(state) {
                    return out;
                }
            }
            /* A chord with Ctrl, Alt or Meta is a command, never text: no
             * field takes a bare v from a paste it cannot do. */
            if text_char(event.code).is_some() && typed_char(&event).is_none() {
                return EventOutcome::Idle;
            }
            super::on_key::on_key(state, event.code)
        }
        InputKind::ButtonDown => super::on_pointer::on_pointer(state, event.x, event.y),
        InputKind::KeyUp | InputKind::ButtonUp => super::hold_sign::release(state),
        InputKind::Wheel => super::etna_scroll::scroll(state, event.delta_y),
        _ => EventOutcome::Idle,
    }
}
