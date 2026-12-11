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

//! The graph a file means. Seals are in path byte order and tasks in id byte
//! order, the lists of each task sorted, so the index of a task is the rank of its id: the
//! number the events carry.

use alloc::vec::Vec;

use super::units::{Allowance, Role};

/// The task number an event carries when it is about the whole project.
pub const PROJECT: u16 = 0xFFFF;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seal {
    /// The path of the test in the worktree.
    pub path: Vec<u8>,
    /// BLAKE3 of the bytes of the test.
    pub hash: [u8; 32],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Task {
    pub id: Vec<u8>,
    pub title: Vec<u8>,
    /// The indices of the tasks that must merge first, ascending.
    pub after: Vec<u16>,
    /// The folders the task may write, sorted.
    pub writes: Vec<Vec<u8>>,
    /// The indices of the seals it must turn green, ascending.
    pub proves: Vec<u16>,
    pub limit: Allowance,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graph {
    pub project: Vec<u8>,
    /// BLAKE3 of the user prompt.
    pub prompt: [u8; 32],
    pub seals: Vec<Seal>,
    /// The model of each role, in `Role::ALL` order.
    pub roles: [Vec<u8>; 4],
    pub budget: Allowance,
    pub tasks: Vec<Task>,
}

impl Graph {
    pub fn model(&self, role: Role) -> &[u8] {
        &self.roles[role as usize]
    }

    pub fn task_index(&self, id: &[u8]) -> Option<u16> {
        self.tasks.binary_search_by(|t| t.id.as_slice().cmp(id)).ok().map(|i| i as u16)
    }

    pub fn seal_index(&self, path: &[u8]) -> Option<u16> {
        self.seals.binary_search_by(|s| s.path.as_slice().cmp(path)).ok().map(|i| i as u16)
    }

    pub fn task(&self, index: u16) -> Option<&Task> {
        self.tasks.get(usize::from(index))
    }
}
