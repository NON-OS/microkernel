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

//! The one view of the bytes of a run (ADR 0004, cost page, left open): a
//! slice over the directmap of the run of a `Live` entry, lent to `f` while
//! the ticket of that entry is borrowed whole, so no `finish` and no second
//! view can run meanwhile. `f` may yield (the stage of step 9); a thread
//! killed at a yield is parked and never returns to it, so the slice is
//! never used once its entry can be made `Dying` and drained.

use super::entry::Ticket;
use super::hands::Hands;
use super::kernel::Kernel;
use crate::memory::layout::{DIRECTMAP_BASE, DIRECTMAP_SIZE};
use crate::memory::phys::PAGE_SIZE_U64;

/// `f` on the bytes of the run of `t`, or `None` when `t` holds no run or
/// the run lies outside the directmap.
pub(crate) fn with_run<R>(t: &mut Ticket, f: impl FnOnce(&mut [u8]) -> R) -> Option<R> {
    let (start, pages) = Kernel.hold(|b| b.run_of(t))?;
    let len = u64::try_from(pages.get()).ok()?.checked_mul(PAGE_SIZE_U64)?;
    if start.checked_add(len).is_none_or(|end| end > DIRECTMAP_SIZE) {
        return None;
    }
    let at = usize::try_from(DIRECTMAP_BASE.checked_add(start)?).ok()?;
    let len = usize::try_from(len).ok()?;
    // SAFETY: [start, start + len) lies inside the directmap, which maps all
    // physical memory writable, and is the run the entry of `t` holds while
    // `Live`: claimed for it, never lent or mapped to a user, read by the
    // loader only through this slice, and freed only by the worker that
    // makes the entry `Freed`, which no worker does to a `Live` entry and
    // `finish` cannot do while `t` is borrowed here. The entry leaves `Live`
    // only by `orphan`, once its thread is finalized, or by the stale check
    // of a later call of the same thread. A thread killed while `f` yields
    // or is switched out never runs on in `f`: the scheduler parks it
    // (`yield_body/perform.rs:63`, `preemption/switch.rs:79`) and `park`
    // returns `!` (`process/exit/park.rs:34`), so no access through this
    // slice follows the drain of the run. The slice lives only for `f`.
    let run = unsafe { core::slice::from_raw_parts_mut(at as *mut u8, len) };
    Some(f(run))
}
