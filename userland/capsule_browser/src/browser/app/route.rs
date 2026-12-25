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

use super::browser::Browser;
use super::cards;
use crate::browser::event::forget_site::forget;
use crate::browser::event::{on_event, on_pages, tab_key, toolbar_key};
use crate::browser::tab_groups::inherit;
use crate::browser::ui::toolbar_key::forget_key;

impl Browser {
    /* One input event to whatever takes it: the tab keys, the toolbar's
     * keys, a page the window draws itself, then the tab in view. The pointer on the window
     * has left the tab strip, which its next paint shows. */
    pub(super) fn route(&mut self, event: InputEvent) -> EventOutcome {
        if event.is_pointer() {
            self.bar.left();
        }
        self.shell.cards = cards::cards(&self.tabs);
        self.gather_sites();
        if let Some(out) = tab_key(&mut self.tabs, &event, inherit(&self.shell)) {
            return self.shown_tab(out);
        }
        /* Ctrl+Shift+Delete forgets the site in view across every tab. */
        if event.is_key_down() && forget_key(event.code, event.flags) {
            forget(&mut self.tabs, &mut self.shell);
            return EventOutcome::Repaint;
        }
        if let Some(out) = toolbar_key(self.tabs.active_mut(), &mut self.shell, &event) {
            return out;
        }
        if let Some(out) = on_pages(&mut self.tabs, &mut self.shell, &event) {
            return out;
        }
        on_event(self.tabs.active_mut(), &mut self.shell, event)
    }
}
