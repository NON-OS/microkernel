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

//! The swapchain driven: a drawn buffer presented and settled or given back,
//! and every surface released as the pair goes.

use core::mem;

use nonos_app_skeleton::swap::{Damage, Pending};
use nonos_libc::mk_surface_release;

use super::super::swap_copy::Area;
use super::types::Buffers;

impl Buffers {
    /// The present of buffer `i` with `damage`; None without a chain.
    pub fn present(&self, i: usize, damage: Area) -> Option<Pending> {
        let (x, y, width, height) = damage;
        Some(self.swap.as_ref()?.present(i, Damage { x, y, width, height }))
    }

    /// The answer of the compositor: taken, buffer `i` is shown.
    pub fn settle(&mut self, p: Pending, taken: bool) -> bool {
        self.swap.as_mut().is_some_and(|s| s.settle(p, taken).is_ok()) && taken
    }

    /// Buffer `i` given back undrawn.
    pub fn cancel(&mut self, i: usize) {
        if let Some(s) = self.swap.as_mut() {
            s.cancel(i);
        }
    }

    /// Each surface still registered released, and the pixels of one the
    /// kernel would not let go of kept for good, since it may still map
    /// them. True when every one was let go of.
    pub fn release(&mut self) -> bool {
        self.swap = None;
        let mut all = true;
        for (h, px) in self.handles.iter_mut().zip(self.px.iter_mut()) {
            let handle = mem::take(h);
            if handle != 0 && mk_surface_release(handle) < 0 {
                mem::forget(mem::take(px));
                all = false;
            }
        }
        all
    }
}

/// A pair dropped is let go of first: no pixels a surface still names go
/// back to the heap.
impl Drop for Buffers {
    fn drop(&mut self) {
        let _ = self.release();
    }
}
