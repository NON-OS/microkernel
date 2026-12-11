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

//! A send queued for the clock, and the sessions told when what they queued
//! was dropped unwritten.

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use super::done::Done;
use super::queue::{Frame, Job};
use super::shared::{FAILED, QUEUE};
use crate::protocol::{E_BUSY, E_OK};

/// Queue `frames` for `owner` session; E_BUSY when they do not fit.
pub fn enqueue(owner: Option<(u32, u32)>, frames: Vec<Frame>, done: Done) -> u16 {
    let job = Job { owner, frames: frames.into_iter().collect::<VecDeque<_>>(), done };
    match QUEUE.lock().push(job) {
        Ok(()) => E_OK,
        Err(_) => E_BUSY,
    }
}

/// Whether frames of this session were dropped unwritten since it last
/// asked; asking clears it.
pub fn take_failure(pid: u32, id: u32) -> bool {
    let mut failed = FAILED.lock();
    let before = failed.len();
    failed.retain(|&s| s != (pid, id));
    failed.len() != before
}

/// The link went away: what was queued for it goes, its clients are told.
pub fn lost() {
    let dropped = QUEUE.lock().drain();
    mark(dropped.iter().filter_map(|j| j.owner));
}

pub(super) fn mark(owners: impl Iterator<Item = (u32, u32)>) {
    let mut failed = FAILED.lock();
    for o in owners {
        if !failed.contains(&o) {
            failed.push(o);
        }
    }
}
