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

//! The box's parent against stand-in boxes: one that ends, one that never
//! does, one that floods its output, and one whose wait fails. Each ends
//! within its limits, and a box past a limit is killed.

use agent_run::tide::Clock;
use agent_run::watch::{watch, Child, Exited, Limits, KILLED};

struct Fake {
    /// Waits left before the box ends by itself; `None` never ends.
    ends_after: Option<u32>,
    /// Bytes printed on each drain while it runs.
    prints: Vec<u8>,
    drained_this_wait: bool,
    broken_wait: bool,
    waits: u32,
    killed: bool,
}

impl Fake {
    fn new(ends_after: Option<u32>, prints: &[u8]) -> Fake {
        Fake {
            ends_after,
            prints: prints.to_vec(),
            drained_this_wait: false,
            broken_wait: false,
            waits: 0,
            killed: false,
        }
    }
}

impl Child for Fake {
    fn wait(&mut self, _ms: u32) -> Result<Option<i32>, &'static str> {
        self.waits += 1;
        assert!(self.waits < 1_000, "the parent kept waiting on the box");
        self.drained_this_wait = false;
        if self.killed {
            return Ok(Some(KILLED));
        }
        if self.broken_wait {
            return Err("no such child");
        }
        Ok(match self.ends_after {
            Some(n) if self.waits >= n => Some(0),
            _ => None,
        })
    }
    fn drain(&mut self, buf: &mut [u8]) -> usize {
        if self.killed || self.drained_this_wait {
            return 0;
        }
        self.drained_this_wait = true;
        let n = self.prints.len().min(buf.len());
        buf[..n].copy_from_slice(&self.prints[..n]);
        n
    }
    fn kill(&mut self) {
        self.killed = true;
    }
}

/// Moves 100 ms on each read, as one slice of waiting would.
struct Tick(u64);
impl Clock for Tick {
    fn now_ms(&mut self) -> u64 {
        self.0 += 100;
        self.0
    }
}

const LIMITS: Limits = Limits { wall_ms: 2_000, output_bytes: 64, slice_ms: 100 };

#[test]
fn a_box_that_ends_gives_its_status_and_output() {
    let mut c = Fake::new(Some(3), b"ok\n");
    let got = watch(&mut c, &mut Tick(0), LIMITS).unwrap();
    assert_eq!(got, Exited { exit: 0, output: b"ok\n".repeat(4) });
    assert!(!c.killed);
}

#[test]
fn a_box_that_never_ends_is_killed_at_its_time_limit() {
    let mut c = Fake::new(None, b"");
    let end = watch(&mut c, &mut Tick(0), LIMITS).unwrap_err();
    assert_eq!((end.why, end.started, end.exit), ("killed at its time limit", true, KILLED));
    assert!(c.killed, "the kernel is asked to kill it");
    assert!(c.waits <= 25, "it stops on the clock: {} waits", c.waits);
}

#[test]
fn a_box_that_floods_its_output_is_killed_and_the_output_kept_to_the_cap() {
    let mut c = Fake::new(None, &[b'x'; 40]);
    let end = watch(&mut c, &mut Tick(0), LIMITS).unwrap_err();
    assert_eq!(end.why, "it printed more than its output limit");
    assert!(c.killed);
    assert!(c.waits <= 3, "killed at the drain past the cap, not at the time limit");
}

#[test]
fn a_box_that_cannot_be_waited_on_is_killed() {
    let mut c = Fake::new(None, b"");
    c.broken_wait = true;
    let end = watch(&mut c, &mut Tick(0), LIMITS).unwrap_err();
    assert_eq!(end.why, "its parent could not wait on it");
    assert!(c.killed);
}
