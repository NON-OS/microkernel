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

//! The things the included driver files take from `nonos_libc`: the input
//! event and its kinds, a post that records each event on this thread, and
//! the absolute-range file of libc.

use std::cell::RefCell;

mod dma;

pub use dma::MK_DMA_MAP_COHERENT;
pub use dma::{grant_length, mk_dma_map, mk_dma_unmap, unmapped, DmaMapOut, GRANT};

#[path = "../../../libc/src/surface_registry/abs.rs"]
mod abs;

pub use abs::{input_abs_scale, INPUT_ABS_MAX};

pub const INPUT_KIND_KEY_DOWN: u16 = 0;
pub const INPUT_KIND_KEY_UP: u16 = 1;
pub const INPUT_KIND_POINTER_REL: u16 = 2;
pub const INPUT_KIND_POINTER_ABS: u16 = 3;
pub const INPUT_KIND_WHEEL: u16 = 4;
pub const INPUT_KIND_BUTTON_DOWN: u16 = 5;
pub const INPUT_KIND_BUTTON_UP: u16 = 6;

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
    static REFUSE: core::cell::Cell<u64> = const { core::cell::Cell::new(0) };
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// The errno the kernel answers a post with when its input queue is full.
const ENOMEM: i64 = 12;

pub fn mk_input_event_post(ev: *const InputEvent) -> i64 {
    let left = REFUSE.with(|r| r.get());
    if left > 0 {
        REFUSE.with(|r| r.set(left - 1));
        return -ENOMEM;
    }
    // SAFETY: the caller hands a live InputEvent, as the real call requires.
    POSTED.with(|p| p.borrow_mut().push(unsafe { *ev }));
    0
}

/// The next `n` posts on this thread find the queue full: refused, not kept.
pub fn refuse_posts(n: u64) {
    REFUSE.with(|r| r.set(n));
}

/// A console line, kept for the test to read.
pub fn mk_debug(line: &[u8]) -> i64 {
    LOG.with(|l| l.borrow_mut().push(String::from_utf8_lossy(line).into_owned()));
    line.len() as i64
}

/// Every console line on this thread since the last call, oldest first.
pub fn logged() -> Vec<String> {
    LOG.with(|l| std::mem::take(&mut *l.borrow_mut()))
}

/// Every event posted on this thread since the last call, oldest first.
pub fn posted() -> Vec<InputEvent> {
    POSTED.with(|p| std::mem::take(&mut *p.borrow_mut()))
}

mod safe_forms;
pub use safe_forms::*;
