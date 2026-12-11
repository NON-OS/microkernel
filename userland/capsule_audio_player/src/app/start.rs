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

//! The window as it opens, and a library listed again while it was empty.
//! Both begin a track load (`queue::began`), and the ticks carry it on.

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::String;
use nonos_toolkit::design::scale::scale;

use super::queue::began;
use super::{PlayerApp, WINDOW_H, WINDOW_W};
use crate::library::{next_rescan_ms, same_path, Library, Queue};
use crate::model::TrackMeta;
use crate::track::{begin_track, blank};
use crate::transport::{FeedSink, LateSink, Transport};
use crate::ui::{Frame, UiState};

impl PlayerApp {
    pub fn new() -> PlayerApp {
        // Found now or when play is next pressed (transport/late_sink.rs): a
        // track still loads and shows its waveform without it, and play says
        // there is no audio output rather than sitting in Playing forever.
        let sink: Box<dyn FeedSink> = Box::new(LateSink::new());
        let mut transport = Transport::new(sink);
        let mut meta =
            TrackMeta { title: String::new(), artist: String::new(), format: String::new() };
        let library = Library::scan();
        let mut queue = Queue::new();
        for i in 0..library.tracks.len() {
            queue.enqueue(i);
        }
        // Begun here and carried on from the ticks, so the window is up and
        // painting while the first track reads and decodes.
        let (loading, trouble) = match queue.current().and_then(|i| library.get(i)) {
            Some(t) => began(begin_track(&mut transport, &mut meta, t, false)),
            // Nothing ships with the system: an empty library waits for
            // the own music of the person, and the page says how to add it.
            None => (None, None),
        };
        let library_error = library.error;
        PlayerApp {
            transport,
            meta,
            waveform: blank(),
            library,
            queue,
            shuffle: false,
            repeat: false,
            ui: UiState::new(),
            frame: Frame::new(),
            ticks: 0,
            dims: (scale().px(WINDOW_W), scale().px(WINDOW_H)),
            retries: 24,
            rescan_ms: next_rescan_ms(library_error, nonos_libc::mk_uptime_ms()),
            trouble,
            loading,
            outside: None,
            arg_due_ms: 0,
            release_ms: None,
            fetch_line: String::new(),
            downloads: crate::fetch::list::Downloads::new(),
            fetching: None,
            master: crate::audio_client::master(),
            master_due_ms: 0,
        }
    }

    pub(super) fn rescan(&mut self) -> bool {
        if self.retries == 0 || !self.library.tracks.is_empty() {
            return false;
        }
        let now = nonos_libc::mk_uptime_ms();
        if now < self.rescan_ms {
            return false;
        }
        self.retries -= 1;
        self.library = Library::scan();
        self.rescan_ms = next_rescan_ms(self.library.error, nonos_libc::mk_uptime_ms());
        if self.library.tracks.is_empty() {
            return false;
        }
        self.retries = 0;
        self.queue = Queue::new();
        for i in 0..self.library.tracks.len() {
            self.queue.enqueue(i);
        }
        // A handed-over file playing from outside the library goes on: if it
        // is one of the tracks just listed, it becomes that entry.
        if let Some(t) = self.outside.as_ref() {
            let listed = self.library.tracks.iter().position(|l| same_path(&l.path, &t.path));
            if let Some(i) = listed {
                self.queue.focus(i);
                self.outside = None;
            }
            return true;
        }
        let Self { library, queue, transport, meta, waveform, trouble, loading, .. } = self;
        if let Some(t) = queue.current().and_then(|i| library.get(i)) {
            (*loading, *trouble) = began(begin_track(transport, meta, t, false));
            *waveform = blank();
        }
        true
    }
}
