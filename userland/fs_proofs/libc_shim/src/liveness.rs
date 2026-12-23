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

//! MkPidAlive: every pid lives, but pid 0 and those a test ended, and each
//! ask is counted, so a test can hold a sweep to the asks it makes.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

thread_local! {
    static ENDED: RefCell<BTreeSet<u32>> = const { RefCell::new(BTreeSet::new()) };
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

pub fn mk_pid_alive(pid: u32) -> bool {
    ASKED.with(|a| a.set(a.get().saturating_add(1)));
    pid != 0 && ENDED.with(|e| !e.borrow().contains(&pid))
}

/// `pid` ends: MkPidAlive answers false for it from now on.
pub fn end_pid(pid: u32) {
    ENDED.with(|e| e.borrow_mut().insert(pid));
}

/// How many times MkPidAlive was asked since the last call.
pub fn take_alive_asks() -> usize {
    ASKED.with(|a| a.replace(0))
}
