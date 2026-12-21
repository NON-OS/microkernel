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

//! The books as the kernel keeps them: one lock that masks interrupts, since
//! the drain takes it at the tick of every CPU, the directmap to zero a
//! unit, the frame allocator to claim and free a run, and the console.
//!
//! Lock order: `PID_ALLOC_LOCK` (process/core/table/pid.rs), held where a pid
//! is handed out and `check_reused` reads the books, then the lock of the
//! books, then the lock of an account inside it (account.rs); the books never
//! take the first. Neither of the last two is held while the frame allocator,
//! the heap or the serial port is asked. Entries and records leave a hold
//! before they drop.

use core::fmt::Write;

use super::super::stage_bounds::Pages;
use super::books::Books;
use super::hands::{Hands, Note};
use crate::memory::phys::allocator::{self, FreeReport, PhysPromise};
use crate::memory::phys::error::PhysAllocError;
use crate::memory::phys::PAGE_SIZE_U64;
use crate::sys::sync::IrqMutex;

static BOOKS: IrqMutex<Books<PhysPromise>> = IrqMutex::new(Books::new());

/// The hands of the kernel on the books.
pub(super) struct Kernel;

impl Hands for Kernel {
    type Promise = PhysPromise;

    fn hold<R>(&mut self, f: impl FnOnce(&mut Books<PhysPromise>) -> R) -> R {
        f(&mut BOOKS.lock())
    }

    fn promise(&mut self, pages: Pages) -> Option<PhysPromise> {
        allocator::phys_promise_run(pages.get())
    }

    fn zero(&mut self, start: u64, from: usize, pages: usize) -> bool {
        zero_unit(start, from, pages)
    }

    fn claim(&mut self, pages: Pages) -> Result<u64, PhysAllocError> {
        allocator::phys_claim_promised(pages.get())
    }

    fn free(&mut self, start: u64, pages: Pages) -> FreeReport {
        allocator::phys_free_zeroed_reported(start, pages.get())
    }

    fn pause(&mut self) {
        crate::smp::serve_shootdowns();
        crate::sched::yield_now();
    }

    fn second(&mut self) -> u64 {
        crate::time::timestamp_secs()
    }

    fn free_frames(&mut self) -> (usize, usize) {
        (allocator::phys_total_free_frames(), allocator::phys_low_water())
    }

    fn line(&mut self, note: &Note) {
        let mut line = crate::sys::serial::Line::new();
        if write!(line, "{note}").is_ok() {
            line.end();
        }
    }
}

/// Zero `pages` frames of the run at `start`, from frame `from`, through the
/// zeroing of the allocator; false for a unit outside the directmap, which
/// the books then withhold rather than free unzeroed.
fn zero_unit(start: u64, from: usize, pages: usize) -> bool {
    let offset = u64::try_from(from).ok().and_then(|f| f.checked_mul(PAGE_SIZE_U64));
    offset.and_then(|o| start.checked_add(o)).is_some_and(|at| allocator::phys_zero_held(at, pages))
}
