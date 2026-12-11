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

//! The list as the page reads and edits it: its rows, a link added, the
//! one running, and finished rows taken off.

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use super::{Downloads, Row, State, MAX_ROWS};

impl Downloads {
    pub const fn new() -> Downloads {
        Downloads { rows: Vec::new(), next_id: 1 }
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn get(&self, id: u32) -> Option<&Row> {
        self.rows.iter().find(|r| r.id == id)
    }

    pub(super) fn get_mut(&mut self, id: u32) -> Option<&mut Row> {
        self.rows.iter_mut().find(|r| r.id == id)
    }

    /// Ask for `url`, called `name`. Its id, or None when the same address
    /// is already waiting or running.
    pub fn add(&mut self, url: &str, name: &str) -> Option<u32> {
        let busy = |r: &Row| matches!(r.state, State::Queued | State::Running | State::Stopping);
        if self.rows.iter().any(|r| r.url == url && busy(r)) {
            return None;
        }
        if self.rows.len() >= MAX_ROWS {
            let oldest = self.rows.iter().position(Row::finished)?;
            self.rows.remove(oldest);
        }
        let id = self.next_id.max(1);
        self.next_id = id.wrapping_add(1).max(1);
        self.rows.push(Row {
            id,
            url: String::from(url),
            name: String::from(name),
            state: State::Queued,
            done: 0,
            total: None,
            speed: 0,
            mark_ms: 0,
            mark_done: 0,
        });
        Some(id)
    }

    /// The download running, or stopping, if any.
    pub fn active(&self) -> Option<u32> {
        let on = |r: &&Row| matches!(r.state, State::Running | State::Stopping);
        self.rows.iter().find(on).map(|r| r.id)
    }

    /// Take `id` off the list, unless it is running.
    pub fn remove(&mut self, id: u32) -> bool {
        let Some(at) = self.rows.iter().position(|r| r.id == id) else { return false };
        if !self.rows[at].finished() {
            return false;
        }
        self.rows.remove(at);
        true
    }

    /// Take every finished row off.
    pub fn clear_finished(&mut self) {
        self.rows.retain(|r| !r.finished());
    }
}
