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

//! The box's limits, held by its parent with the kernel's own calls: the
//! wall time by waiting with a timeout (MkWait) and killing at the limit
//! (MkKill), the output by draining (MkProcOutput) and killing once the
//! box has printed more than it may. The kernel does the killing; this
//! loop only decides when, and never waits longer than one slice at a time.

use alloc::vec::Vec;

use crate::ports::BoxEnd;
use crate::tide::Clock;

/// One started box, as its parent reaches it.
pub trait Child {
    /// Waits up to `ms` for the box to end: its exit status, or `None`
    /// while it still runs.
    fn wait(&mut self, ms: u32) -> Result<Option<i32>, &'static str>;
    /// What the box printed since the last drain, into `buf`.
    fn drain(&mut self, buf: &mut [u8]) -> usize;
    /// Ends the box now.
    fn kill(&mut self);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub wall_ms: u64,
    pub output_bytes: usize,
    /// The longest one wait may block, so the output is drained in time.
    pub slice_ms: u32,
}

/// A box that ended by itself: its status and all it printed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exited {
    pub exit: i32,
    pub output: Vec<u8>,
}

/// The status a kill leaves, as the box's `[BOX]` report gives it.
pub const KILLED: i32 = -9;

/// Watches `child` until it ends or a limit is reached; a box past a limit
/// is killed and reported, never waited on further.
pub fn watch(
    child: &mut dyn Child,
    clock: &mut dyn Clock,
    limits: Limits,
) -> Result<Exited, BoxEnd> {
    let start = clock.now_ms();
    let mut output = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        if drain(child, &mut buf, &mut output, limits.output_bytes) {
            return Err(stop(child, limits, "it printed more than its output limit"));
        }
        match child.wait(limits.slice_ms) {
            Ok(Some(exit)) => {
                if drain(child, &mut buf, &mut output, limits.output_bytes) {
                    return Err(BoxEnd {
                        why: "it printed more than its output limit",
                        started: true,
                        exit,
                    });
                }
                return Ok(Exited { exit, output });
            }
            Ok(None) => {}
            Err(_) => return Err(stop(child, limits, "its parent could not wait on it")),
        }
        if clock.now_ms().saturating_sub(start) >= limits.wall_ms {
            return Err(stop(child, limits, "killed at its time limit"));
        }
    }
}

/// Drains what is waiting; true once the box has printed past `cap`.
fn drain(child: &mut dyn Child, buf: &mut [u8], output: &mut Vec<u8>, cap: usize) -> bool {
    loop {
        let n = child.drain(buf).min(buf.len());
        if n == 0 {
            return false;
        }
        let room = cap.saturating_sub(output.len());
        output.extend_from_slice(&buf[..n.min(room)]);
        if n > room {
            return true;
        }
    }
}

fn stop(child: &mut dyn Child, limits: Limits, why: &'static str) -> BoxEnd {
    child.kill();
    // Reaped if the kill has landed; the report does not wait for it.
    let _ = child.wait(limits.slice_ms);
    BoxEnd { why, started: true, exit: KILLED }
}
