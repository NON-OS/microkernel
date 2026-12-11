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

//! The list on the Downloads page: every link the person asked for, in the order
//! asked, where each stands, and what can be done with it. Pure, so the
//! proofs hold it; the worker that does the downloading is `job.rs`, and one
//! download runs at a time (two over an onion route only halve each other).

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

mod rows;
mod worker;

/// The most rows kept. Past it the oldest finished ones go first.
pub const MAX_ROWS: usize = 64;
/// The speed is measured over at least this long, so a burst of buffered
/// bytes does not read as a fast link.
const SPEED_WINDOW_MS: i64 = 1_000;

/// Where one download stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum State {
    /// Waiting for the one before it.
    Queued,
    Running,
    /// Asked to stop; the worker stops at its next read.
    Stopping,
    /// In the music folder at this path.
    Done(String),
    /// Stopped with this sentence. `resumable`: what came is kept, and the
    /// next try asks the server for the rest.
    Failed {
        why: &'static str,
        resumable: bool,
    },
    /// Stopped by the person; what came is kept.
    Cancelled,
}

/// One row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: u32,
    /// The address as given, to fetch again.
    pub url: String,
    /// What the row is called: the file the address names.
    pub name: String,
    pub state: State,
    pub done: u64,
    pub total: Option<u64>,
    /// Bytes a second, smoothed; 0 until measured.
    pub speed: u64,
    /// Where the speed was last measured from.
    mark_ms: i64,
    mark_done: u64,
}

/// What can be done to a row, as its buttons offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Cancel,
    Resume,
    Play,
    Remove,
}

impl Row {
    /// The buttons this row shows, most likely first.
    pub fn acts(&self) -> &'static [Act] {
        match self.state {
            State::Queued | State::Running => &[Act::Cancel],
            State::Stopping => &[],
            State::Done(_) => &[Act::Play, Act::Remove],
            State::Failed { resumable: true, .. } | State::Cancelled => &[Act::Resume, Act::Remove],
            // Trying again would get the same answer: not an MP3, too large.
            State::Failed { resumable: false, .. } => &[Act::Remove],
        }
    }

    /// Whole seconds left at the measured speed, when both are known.
    pub fn eta_secs(&self) -> Option<u64> {
        let total = self.total?;
        if self.speed == 0 || self.state != State::Running {
            return None;
        }
        Some(total.saturating_sub(self.done).div_ceil(self.speed))
    }

    fn finished(&self) -> bool {
        matches!(self.state, State::Done(_) | State::Failed { .. } | State::Cancelled)
    }
}

#[derive(Default)]
pub struct Downloads {
    rows: Vec<Row>,
    next_id: u32,
}
