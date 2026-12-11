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

//! One frame: the view of the transport with what the window adds to it
//! (the progress of a load, the line of a download, the system volume, the
//! trouble of the library), and the scene handed to the frame to paint.

extern crate alloc;

use alloc::string::String;
use nonos_app_skeleton::PaintBuffer;

use super::PlayerApp;
use crate::trouble::{library_trouble, notice};
use crate::ui::Scene;

impl PlayerApp {
    pub(super) fn paint_frame(&mut self, fb: &mut PaintBuffer) {
        self.rescan();
        self.dims = (fb.width, fb.height);
        let mut v = self.transport.view(&self.meta);
        if let Some(loading) = &self.loading {
            v.artist = match loading.progress() {
                Some(p) => alloc::format!("Loading {p}%"),
                None => String::from("Loading..."),
            };
        } else if !self.fetch_line.is_empty() {
            v.artist = self.fetch_line.clone();
        }
        if let Some(m) = self.master {
            v.volume_q15 = crate::volume::q15(m);
            v.muted = m.muted;
        }
        v.shuffle = self.shuffle;
        v.repeat = self.repeat;
        // A handed-over track has the bar while it is up: an empty library is
        // not news about it.
        let library = match self.outside {
            Some(_) => None,
            None => library_trouble(self.library.error, self.library.tracks.len()),
        };
        // A folder that could not be read is a fault, said in red; an empty
        // one is where everyone starts, said as the line under the title.
        let (fault, hint) = match self.library.error {
            Some(_) => (library, None),
            None => (None, library),
        };
        v.notice = notice(self.trouble, v.notice, fault);
        if let (true, Some(h)) = (v.title.is_empty() && v.artist.is_empty(), hint) {
            v.artist = String::from(h);
        }
        let rows = self.rows();
        let playing = if self.outside.is_some() { None } else { self.queue.current() };
        let id = match &self.outside {
            Some(t) => t.path.as_str(),
            None => playing.and_then(|i| self.library.get(i)).map_or("", |t| t.path.as_str()),
        };
        let scene = Scene {
            lib: &self.library,
            queue: &self.queue,
            rows: &rows,
            view: &v,
            wave: &self.waveform,
            playing,
            id,
            level: self.transport.level(),
            downloads: self.downloads.rows(),
        };
        self.frame.paint(fb, &self.ui, &scene);
    }
}
