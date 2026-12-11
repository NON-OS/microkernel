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
//! The work the agents do: districts, buildings, agents and tasks. Each
//! names the kinds that change it.

use alloc::string::String;

use nonos_eventlog::{Outcome, Role};

/// A block of buildings sharing a directory (`edit`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct District {
    pub name: String,
    pub block: u32,
    pub buildings: u32,
}

/// One file (`edit`). `lines` is what the edits added less what they
/// removed; the height of the building follows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Building {
    pub path: String,
    pub district: usize,
    pub tile: (i32, i32),
    pub size: u64,
    pub lines: u64,
    pub edits: u32,
    pub born_ms: u64,
    pub edited_ms: u64,
    pub task: u32,
}

/// An agent seen in a record (`task_open`, `edit`, `command`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    pub id: u16,
    pub role: Role,
    pub task: Option<u32>,
    pub building: Option<usize>,
    /// Where the agent was before `building`, and when it set off: the
    /// street view walks it from one to the other.
    pub from: Option<usize>,
    pub moved_ms: u64,
    pub seen_ms: u64,
    pub halted: bool,
}

impl Agent {
    /// Sends the agent to `to` at `t`, remembering where it set off from.
    pub fn go(&mut self, to: Option<usize>, t: u64) {
        if self.building != to {
            self.from = self.building;
            self.moved_ms = t;
            self.building = to;
        }
    }
}

/// A task and the last verdict on it (`task_open`, `task_close`, `test_run`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub agent: u16,
    pub title: String,
    pub outcome: Option<Outcome>,
    pub passed: u32,
    pub failed: u32,
    pub sealed: bool,
    pub tested_ms: Option<u64>,
}

impl Task {
    /// A task first heard of, untested and still open.
    pub fn new(agent: u16, title: String) -> Task {
        Task { agent, title, outcome: None, passed: 0, failed: 0, sealed: false, tested_ms: None }
    }
}
