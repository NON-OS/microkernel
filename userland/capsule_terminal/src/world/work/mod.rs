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

//! The street's signs of work, fed from outside the scene: the jobs running
//! in this tab (and the board's rows while it is open) and the apps open on
//! the machine, read from the desktop shell's list every few seconds.

mod board;
mod board_keys;
mod board_paint;
mod feed;
mod job_line;
mod net;
pub(super) mod note;
mod open;

pub use board::Board;
pub use job_line::JobLine;

/// How often the apps open on the machine are read, in ms.
const APPS_MS: i64 = 5_000;

#[derive(Default)]
pub struct Work {
    /// Jobs running in this tab, and apps open as the shell last listed them.
    pub running: u8,
    pub apps: u8,
    /// When the apps were last read, in ms; None before the first read.
    apps_ms: Option<i64>,
    /// The anonymity network for the antenna's beacon, and when last asked.
    net: (u8, Option<i64>),
    pub board: Board,
}

impl Work {
    /// Read the apps open, if it is time; a shell that does not answer
    /// leaves the last count standing, and the log says why.
    pub fn poll_apps(&mut self, now_ms: i64) {
        if self.apps_ms.is_some_and(|at| now_ms - at < APPS_MS) {
            return;
        }
        let first = self.apps_ms.replace(now_ms).is_none();
        let was = self.apps;
        match super::rooms::call::list() {
            Ok(rooms) => self.apps = rooms.iter().filter(|r| r.open).count().min(255) as u8,
            Err(why) => note::apps_unread(why),
        }
        if first || self.apps != was {
            note::apps(self.apps);
        }
    }
}
