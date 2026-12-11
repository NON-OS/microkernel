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

//! The work a tick does besides downloads and the volume: a load carried
//! on, the cover read once it is done, and the transport pumped.

use super::{PlayerApp, FRAME_TICKS};
use crate::track::Loaded;
use crate::transport::State;
use crate::trouble::track_trouble;
use crate::ui;

impl PlayerApp {
    /// Read the own cover of the loaded track from its tags, once, for the rail,
    /// the bar and Now Playing; a track without one keeps generated art.
    pub(super) fn show_cover(&mut self) {
        let track = match &self.outside {
            Some(t) => Some(t),
            None => self.queue.current().and_then(|i| self.library.get(i)),
        };
        let Some(t) = track else { return };
        let picture = crate::library::cover_art::read(nonos_libc::mk_getpid(), &t.path);
        // The rail names the track by the title the bar shows, its tags' when
        // they were read.
        let title =
            if self.meta.title.is_empty() { t.title.as_str() } else { self.meta.title.as_str() };
        crate::ui::art::picture::set_current(&t.path, title, picture);
    }

    /// One tick of the load in progress.
    pub(super) fn step_load(&mut self) {
        let Some(loading) = self.loading.as_mut() else { return };
        match loading.step(&mut self.transport, &mut self.meta) {
            Loaded::More => {}
            Loaded::Ready(wave) => {
                let play = loading.play;
                self.loading = None;
                self.waveform = wave;
                // Its length is known now (for an MP3, from the pass of the
                // load), so the Time column of the library can say it.
                if self.outside.is_none() {
                    let ms = self.transport.frames_to_ms(self.transport.dur_frames());
                    let current = self.queue.current().and_then(|i| self.library.tracks.get_mut(i));
                    if let Some(track) = current {
                        track.dur_ms = ms;
                    }
                }
                if play {
                    self.transport.play();
                }
                self.show_cover();
            }
            Loaded::Failed(why) => {
                self.loading = None;
                self.trouble = Some(track_trouble(why));
            }
        }
    }

    pub(super) fn tick_rest(&mut self) -> bool {
        if self.rescan() {
            return true;
        }
        if self.poll_open_arg() {
            return true;
        }
        if self.loading.is_some() {
            self.step_load();
            return true;
        }
        self.release_if_due();
        let was = self.transport.state();
        self.transport.pump();
        if was == State::Playing && self.transport.state() == State::Stopped {
            self.on_eof();
        }
        // The pump pauses only when the sink failed; repaint so the transport
        // bar shows why instead of a play button that silently did nothing.
        if was == State::Playing && self.transport.state() == State::Paused {
            return true;
        }
        if !ui::control::playing(&self.transport) {
            return false;
        }
        self.ticks += 1;
        if self.ticks < FRAME_TICKS {
            return false;
        }
        self.ticks = 0;
        true
    }
}
