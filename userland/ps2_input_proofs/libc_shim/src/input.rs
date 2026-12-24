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

//! The input events the driver posts, kept for the test to read back. The
//! record layout and the kind numbers are the ones in
//! userland/libc/src/surface_registry/types.rs.

use std::cell::{Cell, RefCell};

pub const INPUT_KIND_KEY_DOWN: u16 = 0;
pub const INPUT_KIND_KEY_UP: u16 = 1;
pub const INPUT_KIND_POINTER_REL: u16 = 2;
pub const INPUT_KIND_WHEEL: u16 = 4;
pub const INPUT_KIND_BUTTON_DOWN: u16 = 5;
pub const INPUT_KIND_BUTTON_UP: u16 = 6;

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
    static EVENTS: RefCell<Vec<InputEvent>> = const { RefCell::new(Vec::new()) };
    static REFUSE: Cell<u64> = const { Cell::new(0) };
}

/// The errno the kernel answers a post with when its input queue is full.
const ENOMEM: i64 = 12;

/// The next `n` posts find the queue full: refused, and not kept.
pub fn refuse_posts(n: u64) {
    REFUSE.with(|r| r.set(n));
}

pub fn mk_input_event_post(ev: *const InputEvent) -> i64 {
    let event = load(ev);
    let left = REFUSE.with(Cell::get);
    if left > 0 {
        REFUSE.with(|r| r.set(left - 1));
        return -ENOMEM;
    }
    EVENTS.with(|e| e.borrow_mut().push(event));
    0
}

/// Everything posted so far, oldest first, leaving the record empty.
pub fn take_events() -> Vec<InputEvent> {
    EVENTS.with(|e| std::mem::take(&mut *e.borrow_mut()))
}

fn load(ev: *const InputEvent) -> InputEvent {
    /*
     * SAFETY: the driver passes a reference to a live InputEvent, as the
     * real call requires.
     */
    unsafe { *ev }
}
