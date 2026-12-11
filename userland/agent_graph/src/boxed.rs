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

//! The box a task runs in: its folders under the mount of the worktree, as the
//! `allow:` word capsule_linux reads, compiled and hashed by capsule_linux
//! own code. No task box names a destination: every task is offline.

use alloc::vec::Vec;

use agentproof_policy::boxed::folders::may_write;
use agentproof_policy::{Base, Compiled, Policy};

use crate::graph::Task;

/// Where the worktree of a task is mounted in its box.
pub const ROOT: &[u8] = b"/tmp/wt";

/// A worktree path as the box sees it.
pub fn inside(path: &[u8]) -> Vec<u8> {
    [ROOT, b"/", path].concat()
}

pub fn policy(t: &Task) -> Policy {
    Policy {
        base: Base::Folders,
        writes: t.writes.iter().map(|w| inside(w)).collect(),
        connects: Vec::new(),
    }
}

/// The box word of the task, its box and its hash, or why the word cannot be one.
pub fn compile(t: &Task) -> Result<Compiled, &'static str> {
    agentproof_policy::compile(&policy(t))
}

/// Whether the box lets the task write `path`, a worktree path: the same rule
/// capsule_linux applies to every write the program makes.
pub fn writable(t: &Task, path: &[u8]) -> bool {
    may_write(&policy(t).writes, &inside(path))
}
