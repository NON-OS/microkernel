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
//! What agents do: open a task, edit a file under it, close it.

use alloc::vec::Vec;

use super::byte_enum::byte_enum;
use crate::bytes::{Cursor, Put};
use crate::error::LogError;

byte_enum!(
    /// The part an agent plays: the planner splits a prompt into tasks, a
    /// builder writes and tests them.
    Role { Planner = 0, Builder = 1 }
);

byte_enum!(Outcome { Done = 0, Failed = 1, Abandoned = 2, Refused = 3 });

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskOpen<'a> {
    pub task: u32,
    pub agent: u16,
    pub role: Role,
    /// The task this one was split from; equal to `task` for a root.
    pub parent: u32,
    pub title: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskClose {
    pub task: u32,
    pub agent: u16,
    pub outcome: Outcome,
}

/// One write of one file. `size` is the length of the file after it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edit<'a> {
    pub task: u32,
    pub agent: u16,
    pub added: u32,
    pub removed: u32,
    pub size: u64,
    pub path: &'a str,
}

impl<'a> TaskOpen<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut p = Put::new(out);
        p.u32(self.task).u16(self.agent).u8(self.role as u8).u32(self.parent).text(self.title);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<TaskOpen<'a>, LogError> {
        Ok(TaskOpen {
            task: c.u32()?,
            agent: c.u16()?,
            role: Role::from_u8(c.u8()?)?,
            parent: c.u32()?,
            title: c.text()?,
        })
    }
}

impl TaskClose {
    pub fn encode(&self, out: &mut Vec<u8>) {
        Put::new(out).u32(self.task).u16(self.agent).u8(self.outcome as u8);
    }

    pub fn decode(c: &mut Cursor<'_>) -> Result<TaskClose, LogError> {
        Ok(TaskClose { task: c.u32()?, agent: c.u16()?, outcome: Outcome::from_u8(c.u8()?)? })
    }
}

impl<'a> Edit<'a> {
    pub fn encode(&self, out: &mut Vec<u8>) {
        let mut p = Put::new(out);
        p.u32(self.task).u16(self.agent).u32(self.added).u32(self.removed).u64(self.size);
        p.text(self.path);
    }

    pub fn decode(c: &mut Cursor<'a>) -> Result<Edit<'a>, LogError> {
        Ok(Edit {
            task: c.u32()?,
            agent: c.u16()?,
            added: c.u32()?,
            removed: c.u32()?,
            size: c.u64()?,
            path: c.text()?,
        })
    }
}
