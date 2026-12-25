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

//! One job as the table holds it, and where its work has got to.

use alloc::vec::Vec;

use crate::jobs::env::JobEnv;
use crate::jobs::work::JobWork;

// Result of stepping a job's work by one bounded slice.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JobProgress {
    Running,
    Done(i32),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JobState {
    Running,
    /* Ctrl+Z: its program stopped or its slices not stepped (pause.rs). */
    Paused,
    Done,
}

pub struct JobRecord {
    pub id: u32,
    pub cmdline: Vec<u8>,
    pub background: bool,
    pub cancel: bool,
    pub status: i32,
    pub state: JobState,
    pub env: JobEnv,
    pub work: JobWork,
}
