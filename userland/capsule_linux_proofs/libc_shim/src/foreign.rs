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

//! MkForeignReply: the answer a parked guest thread is woken with, kept in
//! order for the caller to read back. A thread marked gone has ended, and
//! the kernel refuses to answer it.

use std::cell::RefCell;

const ESRCH: i64 = 3;

thread_local! {
    static REPLIES: RefCell<Vec<(u32, u64)>> = const { RefCell::new(Vec::new()) };
    static GONE: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

/// Answer thread `pid` with `value`, unless it is gone.
pub fn mk_foreign_reply(pid: u32, value: u64) -> i64 {
    if GONE.with(|g| g.borrow().contains(&pid)) {
        return -ESRCH;
    }
    REPLIES.with(|r| r.borrow_mut().push((pid, value)));
    0
}

/// The threads that have ended, in place of those marked before.
pub fn set_gone(tids: Vec<u32>) {
    GONE.with(|g| *g.borrow_mut() = tids);
}

/// Every answer given since the last call, oldest first.
pub fn take_replies() -> Vec<(u32, u64)> {
    REPLIES.with(|r| core::mem::take(&mut *r.borrow_mut()))
}
