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

//! The list as the worker moves it: the next row started, its progress
//! and speed, how it ended, and a row cancelled or queued again.

extern crate alloc;

use alloc::string::String;

use super::{Downloads, Row, State, SPEED_WINDOW_MS};

impl Downloads {
    /// The next to start when none is running: the first queued. Marked
    /// running.
    pub fn start_next(&mut self, now_ms: i64) -> Option<&Row> {
        if self.active().is_some() {
            return None;
        }
        let row = self.rows.iter_mut().find(|r| r.state == State::Queued)?;
        row.state = State::Running;
        row.speed = 0;
        row.mark_ms = now_ms;
        row.mark_done = row.done;
        Some(row)
    }

    /// The progress of the worker for `id` at `now_ms`.
    pub fn progress(&mut self, id: u32, done: u64, total: Option<u64>, now_ms: i64) {
        let Some(r) = self.get_mut(id) else { return };
        r.done = done;
        if total.is_some() {
            r.total = total;
        }
        let span = now_ms.saturating_sub(r.mark_ms);
        if done < r.mark_done {
            // The server started the file again from its first byte.
            r.mark_done = done;
            r.mark_ms = now_ms;
        } else if span >= SPEED_WINDOW_MS {
            let now = (done - r.mark_done).saturating_mul(1000) / span as u64;
            r.speed = if r.speed == 0 { now } else { (r.speed * 3 + now) / 4 };
            r.mark_done = done;
            r.mark_ms = now_ms;
        }
    }

    /// The worker ended `id`: in the music folder at `Ok(path)`, or stopped
    /// with `Err((why, resumable))`. A row the person cancelled stays
    /// cancelled whatever the worker said last.
    pub fn ended(&mut self, id: u32, outcome: Result<String, (&'static str, bool)>) {
        let Some(r) = self.get_mut(id) else { return };
        r.speed = 0;
        r.state = match (outcome, &r.state) {
            (Ok(path), _) => State::Done(path),
            (Err(_), State::Stopping) => State::Cancelled,
            (Err((why, resumable)), _) => State::Failed { why, resumable },
        };
    }

    /// Cancel `id`. True when the worker has to be told: it is running.
    pub fn cancel(&mut self, id: u32) -> bool {
        let Some(r) = self.get_mut(id) else { return false };
        match r.state {
            State::Queued => {
                r.state = State::Cancelled;
                false
            }
            State::Running => {
                r.state = State::Stopping;
                true
            }
            _ => false,
        }
    }

    /// Queue `id` again, to go on from what came. True when it was one
    /// that can be: cancelled, or stopped by the network.
    pub fn resume(&mut self, id: u32) -> bool {
        let Some(r) = self.get_mut(id) else { return false };
        if !matches!(r.state, State::Cancelled | State::Failed { resumable: true, .. }) {
            return false;
        }
        r.state = State::Queued;
        true
    }
}
