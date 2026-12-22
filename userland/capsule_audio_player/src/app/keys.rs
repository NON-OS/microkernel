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

//! The wheel and the keyboard: typing in the Search field, the shortcuts of
//! the player, and the keys the transport takes.

use nonos_app_skeleton::{EventOutcome, MOD_CTRL};

use super::PlayerApp;
use crate::ui;
use crate::ui::search_key::{search_key, SearchKey};
use crate::ui::{Action, View};

impl PlayerApp {
    pub(super) fn on_wheel(&mut self, delta: i32) -> EventOutcome {
        let page = ui::geometry::page(&ui::geometry::shell(self.dims.0, self.dims.1));
        let len = match self.ui.view {
            View::Downloads => self.downloads.rows().len(),
            _ => self.rows().len(),
        };
        let visible = match self.ui.view {
            View::Downloads => ui::screen::downloads_visible(page),
            View::Search => ui::screen::search_visible(page),
            _ => ui::screen::lib_visible(page),
        };
        self.ui.scroll_by(if delta > 0 { -3 } else { 3 }, len, visible);
        EventOutcome::Repaint
    }

    /// Ctrl and a digit goes to a page; on the Search page, typed keys edit
    /// the query and Enter plays the first result; every other key, and every
    /// key elsewhere, goes to the transport.
    pub(super) fn on_key(&mut self, code: u32, flags: u16) -> EventOutcome {
        if let Some(out) = self.focus_key(code, flags) {
            return out;
        }
        if let Some(v) = ui::view::page_key(code, flags & MOD_CTRL != 0) {
            self.ui.go(v);
            return EventOutcome::Repaint;
        }
        if self.ui.view == View::Search {
            match search_key(&mut self.ui.query, code) {
                SearchKey::Edited => {
                    self.ui.scroll = 0;
                    return EventOutcome::Repaint;
                }
                SearchKey::PlayFirst if crate::fetch::is_address(&self.ui.query) => {
                    self.download();
                    return EventOutcome::Repaint;
                }
                SearchKey::PlayFirst => {
                    if let Some(&i) = self.rows().first() {
                        self.select(i);
                    }
                    return EventOutcome::Repaint;
                }
                SearchKey::Pass => {}
            }
        }
        if let Some(s) = ui::shortcut::shortcut(code) {
            self.shortcut(s);
            return EventOutcome::Repaint;
        }
        ui::event::key(&mut self.transport, code)
    }

    pub(super) fn shortcut(&mut self, s: ui::shortcut::Shortcut) {
        use ui::shortcut::Shortcut;
        match s {
            Shortcut::VolumeUp | Shortcut::VolumeDown => {
                let up = s == Shortcut::VolumeUp;
                match self.master {
                    Some(now) => self.set_master(crate::volume::stepped(now, up)),
                    None => {
                        let step = (1 << 15) * i32::from(crate::volume::STEP) / 100;
                        let q = self.transport.volume_q15() + if up { step } else { -step };
                        self.transport.set_volume(q);
                    }
                }
            }
            Shortcut::Mute => {
                self.act(Action::Ctl(ui::Control::Mute));
            }
            Shortcut::Next => self.next_track(),
            Shortcut::Prev => self.prev_track(),
            Shortcut::Shuffle => self.toggle_shuffle(),
            Shortcut::Repeat => self.repeat = !self.repeat,
            Shortcut::Search => self.ui.go(View::Search),
        }
    }
}
