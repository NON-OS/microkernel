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

//! The keys that move and use the keyboard's focus: Tab and Shift+Tab step
//! it, Enter acts on the control it is on, and Esc lets it go. With no focus
//! on show, Enter plays and pauses as before.

use nonos_app_skeleton::EventOutcome::{self, Repaint};
use nonos_app_skeleton::{KEY_ENTER, KEY_ESC, KEY_TAB, MOD_SHIFT};

use super::PlayerApp;
use crate::ui::focus::{placed, step};
use crate::ui::target::Target;

impl PlayerApp {
    /// What the focus key `code` did; None when it is not one here.
    pub(super) fn focus_key(&mut self, code: u32, flags: u16) -> Option<EventOutcome> {
        match code {
            KEY_TAB => {
                self.ui.focus = step(&self.on_show(), self.ui.focus, flags & MOD_SHIFT != 0);
                Some(Repaint)
            }
            KEY_ESC => self.ui.focus.take().map(|_| Repaint),
            KEY_ENTER => {
                let f = self.ui.focus?;
                let r = placed(&self.on_show(), Some(f))?;
                // The field hands the keys to the query: Enter then searches.
                if f == Target::Field {
                    self.ui.focus = None;
                }
                Some(self.on_click(r.cx(), r.cy()))
            }
            _ => None,
        }
    }
}
