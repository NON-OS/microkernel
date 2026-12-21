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
//! Frames promised to one load, each step in one hold of the lock of the
//! allocator (hold.rs): the promise admitted by the rule of promise_rule.rs
//! against the counter of free frames, a frame taken under it, the rest
//! given back. The count, kept beside the state under the same lock
//! (api.rs), is the sum of `left` over every open promise; a step that
//! would take it below 0 is a broken count, reported, never wrapped.

use super::super::types::{AllocatorState, Frame};
use super::hold::Hold;
use super::promise_rule::{admits, after_give_back, after_take};

/// Frames promised to one load and not yet taken. It has no drop of its
/// own: giving back needs the lock, so its holder gives back on its drop
/// (stretched.rs).
#[must_use = "an open promise holds frames until it is given back"]
pub(crate) struct Promise {
    left: usize,
}

impl Promise {
    /// Promise `pages` frames, only when `keep` frames stay free beyond
    /// every promise outstanding.
    pub(crate) fn make(h: &mut impl Hold, pages: usize, keep: usize) -> Option<Self> {
        h.hold_counted(|s, p| admit(s, p, pages, keep)).then_some(Self { left: pages })
    }

    /// One frame of the promise, found by `find` and taken off `promised`
    /// in the same hold; None once all are taken or no frame is free. The
    /// flag is a count that was already below the takes of this promise.
    pub(crate) fn take(
        &mut self,
        h: &mut impl Hold,
        find: impl FnOnce(&mut AllocatorState) -> Option<Frame>,
    ) -> (Option<Frame>, bool) {
        let Some(left) = self.left.checked_sub(1) else { return (None, false) };
        let (frame, broken) = h.hold_counted(|s, p| take_one(s, p, find));
        if frame.is_some() {
            self.left = left;
        }
        (frame, broken)
    }

    /// Give back every frame not taken; true when the count was below them.
    pub(crate) fn give_back(&mut self, h: &mut impl Hold) -> bool {
        let left = core::mem::take(&mut self.left);
        left != 0 && h.hold_counted(|_, p| step(p, after_give_back(*p, left)))
    }
}

fn admit(s: &mut AllocatorState, promised: &mut usize, pages: usize, keep: usize) -> bool {
    if !admits(s.free_frames(), *promised, pages, keep) {
        return false;
    }
    // admits proved promised + pages does not overflow.
    *promised = promised.saturating_add(pages);
    true
}

fn take_one(
    s: &mut AllocatorState,
    promised: &mut usize,
    find: impl FnOnce(&mut AllocatorState) -> Option<Frame>,
) -> (Option<Frame>, bool) {
    let Some(frame) = find(s) else { return (None, false) };
    (Some(frame), step(promised, after_take(*promised)))
}

/// Set the count to `next`, the answer of a rule that saturates; true when
/// it saturated, the count having been below what was asked of it.
fn step(promised: &mut usize, next: Option<usize>) -> bool {
    *promised = next.unwrap_or(0);
    next.is_none()
}
