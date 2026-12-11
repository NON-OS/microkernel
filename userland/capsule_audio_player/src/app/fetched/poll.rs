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

//! Following the running download a tick at a time: its line on the bar,
//! and a finished file added to the library and played.

extern crate alloc;

use alloc::{format, string::String};
use nonos_libc::mk_uptime_ms;

use super::super::PlayerApp;
use crate::fetch::{self, row_text};
use crate::library::{same_path, Track};
use crate::transport::State as Play;
use crate::ui::View;

impl PlayerApp {
    /// Follow the download a tick at a time. True when the window changed.
    pub(in crate::app) fn poll_fetch(&mut self) -> bool {
        let Some(id) = self.fetching else {
            return false;
        };
        let (_, done, total) = fetch::progress();
        self.downloads.progress(id, done, total, mk_uptime_ms());
        let Some(outcome) = fetch::outcome() else {
            return self.bar_moved(id);
        };
        self.fetching = None;
        self.downloads.ended(id, outcome.clone());
        self.fetch_line = String::new();
        if let Ok(path) = outcome {
            self.add_to_library(&path);
            if self.transport.state() != Play::Playing && self.loading.is_none() {
                self.play_path(&path);
            }
        }
        self.start_next();
        true
    }

    /// The line of the bar for the running download; true when it changed.
    fn bar_moved(&mut self, id: u32) -> bool {
        let line = match self.downloads.get(id) {
            Some(r) => format!("Downloading {}: {}", r.name, row_text::status(r)),
            None => String::new(),
        };
        if line == self.fetch_line {
            return false;
        }
        self.fetch_line = line;
        true
    }

    /// A finished download joins the library, unless a rescan already
    /// listed it.
    fn add_to_library(&mut self, path: &str) {
        if self.library.tracks.iter().any(|t| same_path(&t.path, path)) {
            return;
        }
        self.library.tracks.push(Track::from_path(path));
        self.queue.enqueue(self.library.tracks.len() - 1);
    }

    /// Play the file at `path`: its library entry when it has one.
    pub(super) fn play_path(&mut self, path: &str) {
        match self.library.tracks.iter().position(|t| same_path(&t.path, path)) {
            Some(i) => self.select(i),
            None => {
                self.outside = Some(Track::from_path(path));
                self.load_outside();
            }
        }
        self.ui.go(View::NowPlaying);
    }
}
