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

//! The stand-in host of the boot self-test runs (tool_runs.rs): a process
//! table where each pid lives a set number of reads, and a log of every
//! start, read, yield and line told.

use crate::tool_runs::Host;
use std::cell::{Cell, RefCell};

/// Pids from 10 up; a run lives `lives` reads, a service in `fail` is
/// refused at its start.
pub(super) struct StandIn {
    lives: u32,
    fail: &'static [u8],
    reads: Cell<u32>,
    next: Cell<u32>,
    pub(super) log: RefCell<Vec<String>>,
}

impl StandIn {
    pub(super) fn new(lives: u32, fail: &'static [u8]) -> Self {
        let (reads, next, log) = (Cell::new(0), Cell::new(10), RefCell::new(Vec::new()));
        StandIn { lives, fail, reads, next, log }
    }
    fn tell(&self, line: String) {
        self.log.borrow_mut().push(line);
    }
}

impl Host for StandIn {
    fn spawn(&self, service: &[u8], argv: &[u8]) -> Result<u32, i64> {
        self.tell(format!(
            "spawn {} {}",
            String::from_utf8_lossy(service),
            String::from_utf8_lossy(argv)
        ));
        if service == self.fail {
            return Err(-17);
        }
        self.reads.set(0);
        self.next.set(self.next.get() + 1);
        Ok(self.next.get() - 1)
    }
    fn alive(&self, pid: u32) -> bool {
        self.tell(format!("alive {pid}"));
        self.reads.set(self.reads.get() + 1);
        pid == self.next.get() - 1 && self.reads.get() <= self.lives
    }
    fn yield_now(&self) {
        self.tell("yield".into());
    }
    fn ok(&self, tag: &str, label: &str) {
        self.tell(format!("{tag}: {label}"));
    }
    fn error(&self, msg: &str) {
        self.tell(format!("error: {msg}"));
    }
}
