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

//! The input ring as the driver sees it: a post that lands, in order, in a
//! per-thread list, unless a test has the queue refuse it as a full one does.

use std::cell::{Cell, RefCell};

pub const INPUT_KIND_KEY_DOWN: u16 = 0;
pub const INPUT_KIND_KEY_UP: u16 = 1;
pub const INPUT_KIND_POINTER_REL: u16 = 2;
pub const INPUT_KIND_POINTER_ABS: u16 = 3;
pub const INPUT_KIND_WHEEL: u16 = 4;
pub const INPUT_KIND_BUTTON_DOWN: u16 = 5;
pub const INPUT_KIND_BUTTON_UP: u16 = 6;
pub const INPUT_KIND_PAD_BUTTON_DOWN: u16 = 8;
pub const INPUT_KIND_PAD_BUTTON_UP: u16 = 9;
pub const INPUT_KIND_PAD_AXIS: u16 = 10;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct InputEvent {
    pub kind: u16,
    pub flags: u16,
    pub code: u32,
    pub x: i32,
    pub y: i32,
    pub delta_x: i32,
    pub delta_y: i32,
    pub timestamp_ns: u64,
}

thread_local! {
    static POSTED: RefCell<Vec<InputEvent>> = const { RefCell::new(Vec::new()) };
    static REFUSE: Cell<u64> = const { Cell::new(0) };
}

/// The errno the kernel answers a post with when its input queue is full.
const ENOMEM: i64 = 12;

/// The next `n` posts find the queue full: refused, and not kept.
pub fn refuse_posts(n: u64) {
    REFUSE.with(|r| r.set(n));
}

pub fn mk_input_event_post(ev: *const InputEvent) -> i64 {
    // SAFETY: the driver posts a pointer to an event of its own, live and
    // aligned for the call.
    let ev = unsafe { *ev };
    let left = REFUSE.with(Cell::get);
    if left > 0 {
        REFUSE.with(|r| r.set(left - 1));
        return -ENOMEM;
    }
    POSTED.with(|p| p.borrow_mut().push(ev));
    0
}

/// Every event posted since the last take, in order.
pub fn take_posted() -> Vec<InputEvent> {
    POSTED.with(|p| std::mem::take(&mut *p.borrow_mut()))
}
