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

//! Moving through the queue: the end of a track, shuffle, previous and
//! next, and the loads each begins, for a library track or a handed-over
//! one.

use super::PlayerApp;
use crate::track::{begin_track, blank, Loading};
use crate::trouble::track_trouble;

/// A load begun, and what the bar says about it: the reason when the track
/// could not even be opened.
pub(super) fn began(
    result: Result<Loading, &'static str>,
) -> (Option<Loading>, Option<&'static str>) {
    match result {
        Ok(loading) => (Some(loading), None),
        Err(err) => (None, Some(track_trouble(err))),
    }
}

impl PlayerApp {
    pub(super) fn on_eof(&mut self) {
        if self.outside.is_some() {
            if self.repeat {
                self.load_outside();
            } else {
                self.ended();
            }
            return;
        }
        if self.repeat || self.queue.has_next() {
            self.next_track();
        } else {
            self.ended();
        }
    }

    pub(super) fn toggle_shuffle(&mut self) {
        self.shuffle = !self.shuffle;
        if self.shuffle {
            self.queue.shuffle(nonos_libc::mk_time_millis() as u64);
        } else {
            self.queue.restore_order();
        }
    }

    pub(super) fn prev_track(&mut self) {
        if self.back_to_library() {
            return;
        }
        if let Some(i) = self.queue.back() {
            self.load_index(i);
        }
    }

    pub(super) fn next_track(&mut self) {
        if self.back_to_library() {
            return;
        }
        if self.repeat {
            if let Some(i) = self.queue.current() {
                self.load_index(i);
            }
            return;
        }
        if let Some(i) = self.queue.advance() {
            self.load_index(i);
        }
    }

    /// Begin loading the track at `i`, to play once it has loaded. A load
    /// still running for another track is dropped, its file closed.
    pub(super) fn load_index(&mut self, i: usize) {
        if let Some(t) = self.library.get(i) {
            self.outside = None;
            (self.loading, self.trouble) =
                began(begin_track(&mut self.transport, &mut self.meta, t, true));
            self.waveform = blank();
        }
    }

    /// Previous and Next from a handed-over track go back to the current
    /// track of the library, which is where the queue still stands; with an empty
    /// library they leave the handed-over track as it is. True when the
    /// handed-over track was playing.
    pub(super) fn back_to_library(&mut self) -> bool {
        if self.outside.is_none() {
            return false;
        }
        if let Some(i) = self.queue.current() {
            self.load_index(i);
        }
        true
    }

    /// Begin loading the handed-over track again, to play once loaded.
    pub(super) fn load_outside(&mut self) {
        if let Some(t) = self.outside.as_ref() {
            (self.loading, self.trouble) =
                began(begin_track(&mut self.transport, &mut self.meta, t, true));
            self.waveform = blank();
        }
    }
}
