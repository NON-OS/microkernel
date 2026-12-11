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

use nonos_app_skeleton::{EventOutcome, InputEvent};

use super::types::Terminal;
use crate::palette::{decide, Key};

impl Terminal {
    /// The palette key gate, and the first thing the window event path
    /// runs. While it is open every key-down is answered here, so nothing can
    /// reach the tab bindings, the rail or the shell input line behind it.
    pub(super) fn palette_key(&mut self, event: InputEvent) -> Option<EventOutcome> {
        let edited = match decide(self.palette.open, &event) {
            Key::Pass => return None,
            Key::Open => {
                self.palette.show();
                true
            }
            Key::Close => {
                self.palette.hide();
                true
            }
            Key::Pick => return Some(self.palette_pick()),
            Key::Up => return Some(self.palette_step(-1)),
            Key::Down => return Some(self.palette_step(1)),
            Key::Erase => self.palette.backspace(),
            Key::Type(byte) => self.palette.push(byte),
            Key::Swallow => false,
        };
        Some(if edited { EventOutcome::Repaint } else { EventOutcome::Idle })
    }
}
