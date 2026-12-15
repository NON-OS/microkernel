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

//! The state a fresh `Ipc` starts in: every thread running and in a group
//! of its own, nothing queued or delivered.

use alloc::vec;
use alloc::vec::Vec;

use super::super::types::Pid;
use super::types::{Ipc, Queue, TState};

impl Ipc {
    /// `pids` threads, all running, and `endpoints` endpoints, none waited on.
    pub fn new(pids: usize, endpoints: usize) -> Ipc {
        Ipc {
            th: vec![TState::Running; pids],
            space: own_groups(pids),
            next: vec![None; pids],
            queues: vec![Queue { head: None, tail: None }; endpoints],
            inbox: vec![None; pids],
            reply_to: vec![None; pids],
        }
    }
}

/// `0, 1, ..., n - 1` for `n = pids as Pid`, the space of `pids` fresh
/// threads: the slot of pid `p` names `p`.
pub fn own_groups(pids: usize) -> Vec<Pid> {
    let n = pids as Pid;
    let mut space = Vec::new();
    let mut p: Pid = 0;
    while p < n {
        space.push(p);
        p += 1;
    }
    space
}
