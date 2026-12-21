// NONOS Operating System (AGPL-3.0-or-later)
//! The promise of a load (src/memory/frame_alloc/manager/promise.rs), over
//! the model: the rule of the kernel mounted, the promised count kept per
//! test thread beside the frames.

#[path = "../../../../src/memory/phys/allocator/promise_rule.rs"]
mod promise_rule;

use std::cell::Cell;

use super::frames::allocate_frame;
use super::machine::total_free_frames;
use crate::memory::addr::PhysAddr;
use promise_rule::{admits, after_give_back, after_take};

thread_local! {
    static PROMISED: Cell<usize> = const { Cell::new(0) };
}

/// Frames promised and not yet taken, by every promise of this thread.
pub fn promised() -> usize {
    PROMISED.with(Cell::get)
}

/// Frames promised to one load and not yet taken.
pub struct FramePromise {
    left: usize,
}

impl FramePromise {
    pub fn new(pages: usize, keep: usize) -> Option<Self> {
        if !admits(total_free_frames(), promised(), pages, keep) {
            return None;
        }
        PROMISED.with(|p| p.set(p.get() + pages));
        Some(Self { left: pages })
    }

    pub fn frame(&mut self) -> Option<PhysAddr> {
        let left = self.left.checked_sub(1)?;
        let frame = allocate_frame()?;
        PROMISED.with(|p| p.set(after_take(p.get()).expect("a frame of an open promise")));
        self.left = left;
        Some(frame)
    }
}

impl Drop for FramePromise {
    fn drop(&mut self) {
        PROMISED.with(|p| {
            p.set(after_give_back(p.get(), self.left).expect("no more than was promised"))
        });
    }
}
