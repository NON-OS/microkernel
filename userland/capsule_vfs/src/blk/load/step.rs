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

//! One slice of the work, then back to the receive loop.

use nonos_libc::mk_uptime_ms;

use super::rate::ReadRate;
use super::types::{Load, Step};

impl Load {
    /// Read for at most `budget_ms`, then hand control back.
    ///
    /// The budget is what keeps the server answerable. A whole store read in
    /// one go leaves vfs_pool deaf for as long as it takes; a single chunk per
    /// idle slot would make a large store take minutes of wall clock to stage.
    /// Working in short slices gives both: nobody waits longer than one block
    /// request, and an idle machine still stages at close to device speed.
    pub fn step_for(&mut self, budget_ms: u64) -> Step {
        let start = now();
        let step = self.slice(start.saturating_add(budget_ms));
        self.rate.busy_ms = self.rate.busy_ms.saturating_add(now().saturating_sub(start));
        step
    }

    /// How fast the payloads have been read so far (rate.rs).
    pub fn rate(&self) -> ReadRate {
        self.rate
    }

    /// How many entries were left out because the memory free could not
    /// hold them (chunk.rs).
    pub fn short_of_memory(&self) -> usize {
        self.short_of_memory
    }

    fn slice(&mut self, deadline: u64) -> Step {
        loop {
            if self.idx >= self.toc.len() {
                return Step::Done(core::mem::take(&mut self.staged), self.refused);
            }
            if let Err(e) = self.read_chunk() {
                return Step::Failed(e);
            }
            if now() >= deadline {
                return Step::More;
            }
        }
    }
}

fn now() -> u64 {
    mk_uptime_ms().max(0) as u64
}
