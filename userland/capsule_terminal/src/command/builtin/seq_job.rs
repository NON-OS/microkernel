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

//! `seq` at the prompt, written a slice a tick: a hundred thousand lines
//! written at once held the Terminal until the last of them, with no frame
//! drawn and no Ctrl+C read meanwhile. In a pipe or to a file it runs whole,
//! as before (nonos_shell seq.rs).

use nonos_libc::mk_uptime_ms;
use nonos_shell::builtin::seq::{plan, Seq, Step};

use crate::command::output::Output;
use crate::jobs::JobProgress;

/// Rows written a tick at most.
pub const SLICE_ROWS: usize = 4096;
/// How many rows are written between two looks at the clock.
const CHECK_ROWS: usize = 128;
/// The time a tick may give to it, so the frame and the keys keep theirs
/// on a slow machine, where the rows alone would take longer.
pub const SLICE_MS: i64 = 8;

/// A sequence written a slice at a time.
pub struct SeqJob {
    seq: Seq,
}

/// The job for `args`, or None once the reason it cannot run is said.
pub fn prepare(out: &mut Output<'_>, args: &[&[u8]]) -> Option<SeqJob> {
    match plan(args) {
        Ok(seq) => Some(SeqJob { seq }),
        Err(why) => {
            out.writeln(why);
            None
        }
    }
}

impl SeqJob {
    /// Write the next slice: until the rows or the time of a tick run out.
    pub fn step_once(&mut self, out: &mut Output<'_>) -> JobProgress {
        let start = mk_uptime_ms();
        let mut left = SLICE_ROWS;
        while left > 0 {
            let rows = CHECK_ROWS.min(left);
            if let Step::Done(ok) = self.seq.emit(out, rows) {
                return JobProgress::Done(i32::from(!ok));
            }
            left -= rows;
            if mk_uptime_ms().saturating_sub(start) >= SLICE_MS {
                break;
            }
        }
        JobProgress::Running
    }
}
