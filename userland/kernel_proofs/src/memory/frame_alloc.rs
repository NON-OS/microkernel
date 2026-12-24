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
//! The frame allocator a guarded stack takes its frames from: frame numbers
//! handed out in order, a refusal from a chosen one on, and every frame
//! given back counted, per thread.

use std::cell::{Cell, RefCell};

use crate::memory::addr::PhysAddr;

thread_local! {
    static NEXT: Cell<u64> = const { Cell::new(0x10_0000) };
    static REFUSE_FROM: Cell<usize> = const { Cell::new(usize::MAX) };
    static TAKEN: Cell<usize> = const { Cell::new(0) };
    static FREED: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

pub struct Refused;

pub fn allocate_frame() -> Option<PhysAddr> {
    let n = TAKEN.with(Cell::get);
    if n >= REFUSE_FROM.with(Cell::get) {
        return None;
    }
    TAKEN.with(|t| t.set(n + 1));
    let pa = NEXT.with(|f| {
        let pa = f.get();
        f.set(pa + 4096);
        pa
    });
    Some(PhysAddr::new(pa))
}

pub fn deallocate_frame(addr: PhysAddr) -> Result<(), Refused> {
    FREED.with(|f| f.borrow_mut().push(addr.as_u64()));
    Ok(())
}

/// Refuse the frame asked for after `n` were handed out, and every one after.
pub fn refuse_from(n: usize) {
    REFUSE_FROM.with(|r| r.set(n));
}

/// The frames given back on this thread.
pub fn freed() -> Vec<u64> {
    FREED.with(|f| f.borrow().clone())
}
