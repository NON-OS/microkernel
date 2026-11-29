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

//! The terminal's side of the world's hand-offs (world::handoff): the
//! commands this tab has run, from its history, for the almanac to mark,
//! the command the almanac picked, typed at this tab's prompt, after the
//! tab the jobs board's pick runs in is brought in front (its jobs are fed
//! in `front_jobs`).

use alloc::vec::Vec;

use super::types::Terminal;

impl Terminal {
    pub(super) fn world_handoff(&mut self) {
        if self.world.wants_known() {
            let history = &self.cur_ref().history;
            let mut names: Vec<Vec<u8>> = Vec::new();
            for i in 0..history.count() {
                let word =
                    history.get(i).split(|b| b.is_ascii_whitespace()).find(|w| !w.is_empty());
                if let Some(w) = word.filter(|w| !names.iter().any(|n| n == w)) {
                    names.push(w.to_vec());
                }
            }
            self.world.know(names);
        }
        if let Some(tab) = self.world.take_tab().filter(|&t| t < self.tabs.len()) {
            self.active = tab;
        }
        if let Some(line) = self.world.take_typed() {
            self.cur().line.replace(&line);
        }
    }
}
