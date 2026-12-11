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

//! Downloads, seen from the window: an MP3 link pasted into Search joins the
//! Downloads page, which runs them one at a time on the worker (`fetch`); the
//! bar and the page say how each is going, and each finished file joins the
//! library. The first to finish while nothing plays starts playing.

extern crate alloc;

use alloc::{format, string::String};
use nonos_app_skeleton::clients::vfs;
use nonos_libc::{mk_getpid, mk_uptime_ms};

use super::PlayerApp;
use crate::fetch::list::{Act, State};
use crate::fetch::{self, name::file_name};
use crate::ui::View;

mod paste;
mod poll;

const ALREADY: &str = "That link is already downloading; see Downloads";

impl PlayerApp {
    /// Add the address in the Search field to Downloads, and show the page.
    pub(super) fn download(&mut self) {
        let raw = String::from(self.ui.query.trim());
        let url = match nonos_download::parse(&raw) {
            Ok(url) => url,
            Err(why) => {
                self.trouble = Some(why);
                return;
            }
        };
        let shown = file_name(&url.target, "mp3");
        let name = shown.strip_suffix(".mp3").unwrap_or(&shown);
        match self.downloads.add(&raw, name) {
            Some(_) => {
                self.trouble = None;
                self.ui.query.clear();
                self.ui.go(View::Downloads);
                self.start_next();
            }
            None => self.trouble = Some(ALREADY),
        }
    }

    /// The button of a Downloads row.
    pub(super) fn download_act(&mut self, id: u32, act: Act) {
        match act {
            Act::Cancel => {
                if self.downloads.cancel(id) {
                    fetch::cancel();
                }
            }
            Act::Resume => {
                if self.downloads.resume(id) {
                    self.start_next();
                }
            }
            Act::Play => {
                if let Some(State::Done(path)) = self.downloads.get(id).map(|r| r.state.clone()) {
                    self.play_path(&path);
                }
            }
            Act::Remove => {
                let partial =
                    self.downloads.get(id).is_some_and(|r| !matches!(r.state, State::Done(_)));
                if self.downloads.remove(id) && partial {
                    let _ = vfs::unlink(mk_getpid(), part_path(id).as_bytes());
                }
            }
        }
    }

    /// Clear finished, the parts kept for a resume deleted with their rows.
    pub(super) fn clear_downloads(&mut self) {
        let pid = mk_getpid();
        for r in self.downloads.rows() {
            if matches!(r.state, State::Failed { .. } | State::Cancelled) {
                let _ = vfs::unlink(pid, part_path(r.id).as_bytes());
            }
        }
        self.downloads.clear_finished();
        self.ui.scroll = 0;
    }

    /// Start the next waiting download if the worker is free.
    fn start_next(&mut self) {
        if self.fetching.is_some() {
            return;
        }
        let Some(row) = self.downloads.start_next(mk_uptime_ms()) else { return };
        let (id, raw) = (row.id, row.url.clone());
        let started = nonos_download::parse(&raw).and_then(|url| fetch::start(url, part_path(id)));
        match started {
            Ok(()) => self.fetching = Some(id),
            Err(why) => self.downloads.ended(id, Err((why, fetch::transient(why)))),
        }
    }
}

/// Row `id` bytes until whole: a file per row and window, found again on a resume.
fn part_path(id: u32) -> String {
    format!("/tmp/music-{}-{id}.part", mk_getpid())
}
