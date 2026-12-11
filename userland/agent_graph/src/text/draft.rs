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

//! What the lines have said so far, each item with the line that said it so
//! a fault found only once the whole file is read still names its line.

use alloc::vec::Vec;

use crate::graph::{Seal, Unit};

pub struct At<T> {
    pub line: usize,
    pub v: T,
}

/// A line naming a task and one more word: `after`, `writes`, `proves`.
pub type Pair = At<(Vec<u8>, Vec<u8>)>;

#[derive(Default)]
pub struct Draft {
    pub header: bool,
    pub project: Option<At<Vec<u8>>>,
    pub prompt: Option<At<[u8; 32]>>,
    pub seals: Vec<At<Seal>>,
    pub roles: [Option<At<Vec<u8>>>; 4],
    pub budget: [Option<At<u64>>; 4],
    /// Each task id and title.
    pub tasks: Vec<Pair>,
    pub after: Vec<Pair>,
    pub writes: Vec<Pair>,
    pub proves: Vec<Pair>,
    pub limits: Vec<At<(Vec<u8>, Unit, u64)>>,
}

impl Draft {
    pub fn task_line(&self, id: &[u8]) -> Option<usize> {
        self.tasks.iter().find(|t| t.v.0 == id).map(|t| t.line)
    }
}
