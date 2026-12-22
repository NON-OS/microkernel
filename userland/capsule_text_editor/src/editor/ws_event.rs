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

//! Dispatch input to the screen the window is currently showing, and hold the
//! inline name entry that the Editor screen's router hands the keyboard to.

use nonos_app_skeleton::{EventOutcome, InputEvent};
use nonos_toolkit::widgets::Step;

use super::super::app::Editor;
use super::super::home::home_event;
use super::super::sb_entry::{entry_key, EntryOutcome};
use super::super::screen::Screen;
use super::super::settings::settings_event;

#[path = "screen_key.rs"]
pub(in crate::editor) mod screen_key;

impl Editor {
    pub(in crate::editor) fn handle_event(&mut self, event: InputEvent) -> EventOutcome {
        let free = event.is_key_down() && self.entry.is_none() && !self.covered();
        let key = free.then(|| screen_key::screen_key(event.code, event.flags, self.screen));
        if let Some(to) = key.flatten() {
            self.screen = to;
            return EventOutcome::Repaint;
        }
        if self.screen == Screen::Editor {
            return self.handle_editor_event(event);
        }
        let step = self.activity_step(&event);
        if let Some(outcome) = self.activity_event(&event, step) {
            return outcome;
        }
        let outcome = match self.screen {
            Screen::Home => home_event(self, &event),
            _ => settings_event(&mut self.set_ctl, &event),
        };
        match (step, outcome) {
            (Step::Repaint, EventOutcome::Idle) => EventOutcome::Repaint,
            _ => outcome,
        }
    }

    pub(in crate::editor) fn entry_key_event(&mut self, code: u32) -> EventOutcome {
        let Some(entry) = self.entry.as_mut() else {
            return EventOutcome::Idle;
        };
        match entry_key(entry, code, self.owner_pid) {
            EntryOutcome::Pending => {}
            EntryOutcome::Cancelled => self.entry = None,
            EntryOutcome::Committed { renamed } => {
                self.entry = None;
                if let Some((old, new)) = renamed {
                    self.follow_rename(&old, &new);
                }
                self.tree.reload(self.owner_pid);
            }
            EntryOutcome::Failed(e) => {
                self.entry = None;
                self.tree.status = e;
            }
        }
        EventOutcome::Repaint
    }
}
