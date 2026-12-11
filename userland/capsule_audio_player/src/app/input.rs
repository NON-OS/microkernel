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

//! The rows a page lists, and the actions a click or a key names: what
//! each `Action` does to the window.

extern crate alloc;

use alloc::vec::Vec;
use nonos_app_skeleton::EventOutcome;
use nonos_audio_proto::MasterVolume;

use super::PlayerApp;
use crate::ui;
use crate::ui::{Action, View};

impl PlayerApp {
    pub(super) fn rows(&self) -> Vec<usize> {
        match self.ui.view {
            View::Library => ui::screen::rows_for(&self.library, &self.queue, self.ui.lib_tab),
            // An address is not words to match: the page belongs to the download.
            View::Search if crate::fetch::is_address(&self.ui.query) => Vec::new(),
            View::Search => ui::state::filtered(&self.library, &self.ui.query),
            _ => Vec::new(),
        }
    }

    pub(super) fn select(&mut self, i: usize) {
        self.queue.focus(i);
        self.load_index(i);
    }

    pub(super) fn act(&mut self, a: Action) -> EventOutcome {
        match a {
            Action::Go(v) => self.ui.go(v),
            Action::Select(i) => self.select(i),
            Action::LibTab(t) => {
                self.ui.lib_tab = t;
                self.ui.scroll = 0;
            }
            Action::Download => self.download(),
            Action::Fetched(id, act) => self.download_act(id, act),
            Action::ClearDownloads => self.clear_downloads(),
            Action::ClearQuery => {
                self.ui.query.clear();
                self.ui.scroll = 0;
            }
            Action::Ctl(ui::Control::Prev) => self.prev_track(),
            Action::Ctl(ui::Control::Next) => self.next_track(),
            Action::Ctl(ui::Control::Shuffle) => self.toggle_shuffle(),
            Action::Ctl(ui::Control::Repeat) => self.repeat = !self.repeat,
            Action::Ctl(ui::Control::Volume(p)) if self.master.is_some() => {
                self.set_master(crate::volume::at_permille(p))
            }
            Action::Ctl(ui::Control::Mute) if self.master.is_some() => {
                let now = self.master.unwrap_or(MasterVolume::FULL);
                self.set_master(crate::volume::toggled(now))
            }
            Action::Ctl(c) => ui::event::apply(&mut self.transport, c),
        }
        EventOutcome::Repaint
    }

    pub(super) fn hit(&self, x: i32, y: i32) -> Option<Action> {
        let rows = self.rows();
        let lists = ui::Lists {
            rows: &rows,
            queue: self.queue.items(),
            n: self.library.tracks.len(),
            downloads: self.downloads.rows(),
        };
        ui::hit(&self.ui, self.dims, &lists, x, y)
    }

    pub(super) fn on_click(&mut self, x: i32, y: i32) -> EventOutcome {
        match self.hit(x, y) {
            Some(a) => self.act(a),
            None => EventOutcome::Idle,
        }
    }
}
