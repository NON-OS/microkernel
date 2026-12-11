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

//! The stand-in: every call recorded, numbered as libc numbers them only so
//! the tests can tell them apart.

use std::cell::RefCell;

pub const N_MK_IPC_SEND: i64 = 1;
pub const N_MK_IPC_SEND_TO_PID: i64 = 2;
pub const N_MK_IPC_CALL: i64 = 3;
pub const N_MK_IPC_REPLY: i64 = 4;
pub const N_MK_IPC_REPLY_TO: i64 = 5;
pub const N_MK_IPC_RECV: i64 = 6;
pub const N_MK_IPC_RECV_FROM: i64 = 7;
pub const N_MK_IPC_RECV_REQ: i64 = 8;

thread_local! {
    pub static SEEN: RefCell<Vec<(i64, [u64; 6])>> = const { RefCell::new(Vec::new()) };
}

/// # Safety
///
/// None: the stand-in only records its arguments.
pub unsafe fn call_raw(num: i64, args: [u64; 6]) -> i64 {
    SEEN.with(|s| s.borrow_mut().push((num, args)));
    0
}

pub fn last() -> (i64, [u64; 6]) {
    SEEN.with(|s| *s.borrow().last().expect("a call"))
}
