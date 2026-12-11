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

//! Doubles for the two call tables /proc/<pid>/stat and limits read:
//! the nice value of each process (process/ids/nice.rs, which setpriority
//! fills) and the resource limits getrlimit answers (limits/table.rs).
//! Both are set by a test or fuzz target. A nice value is kept in
//! -20..=19, as setpriority clamps every one it stores; a limit may be any
//! pair, where the shipped table holds fixed ones.

use alloc::vec::Vec;
use std::cell::RefCell;

thread_local! {
    static NICE: RefCell<Vec<(u32, i64)>> = const { RefCell::new(Vec::new()) };
    static LIMITS: RefCell<Vec<(u64, (u64, u64))>> = const { RefCell::new(Vec::new()) };
}

/// The nice value of each kernel pid named, in place of those set before.
pub fn set_nice(table: Vec<(u32, i64)>) {
    let kept = table.into_iter().map(|(p, n)| (p, n.clamp(-20, 19))).collect();
    NICE.with(|t| *t.borrow_mut() = kept);
}

/// the answer of nice.rs: the value set for `kernel`, 0 when none was.
pub fn nice_of(kernel: u32) -> i64 {
    NICE.with(|t| t.borrow().iter().find(|(p, _)| *p == kernel).map_or(0, |(_, n)| *n))
}

/// The soft and hard limit of each resource named, in place of those set
/// before; one not named has none.
pub fn set_limits(table: Vec<(u64, (u64, u64))>) {
    LIMITS.with(|t| *t.borrow_mut() = table);
}

/// the answer of the table.rs for `resource`.
pub fn limit_for(resource: u64) -> Option<(u64, u64)> {
    LIMITS.with(|t| t.borrow().iter().find(|(r, _)| *r == resource).map(|(_, l)| *l))
}
