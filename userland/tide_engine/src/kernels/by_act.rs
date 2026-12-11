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
//! An activation-major output that the tasks of a matmul fill in bands of
//! weight rows: activation the outputs of a are row a, `width` values, and each
//! task writes its own weight rows' values into the row of every activation.

use core::marker::PhantomData;
use core::mem::MaybeUninit;

pub struct ByAct<'a> {
    front: *mut f32,
    width: usize,
    batch: usize,
    held: PhantomData<&'a mut [f32]>,
}

// SAFETY: `put` callers write disjoint runs, so tasks on different
// threads never touch the same value through the shared pointer.
unsafe impl Sync for ByAct<'_> {}

impl<'a> ByAct<'a> {
    /// Holds `out`, `batch` rows of `out.len() / batch` values, for the
    /// the whole life of the borrow.
    pub fn new(out: &'a mut [f32], batch: usize) -> Self {
        assert!(batch > 0 && out.len().is_multiple_of(batch), "a whole number of rows");
        let width = out.len() / batch;
        ByAct { front: out.as_mut_ptr(), width, batch, held: PhantomData }
    }

    /// As `new`, over memory not yet written: a `ByAct` only writes, so
    /// none of it is read before the matmul fills it.
    pub fn uninit(out: &'a mut [MaybeUninit<f32>], batch: usize) -> Self {
        assert!(batch > 0 && out.len().is_multiple_of(batch), "a whole number of rows");
        let width = out.len() / batch;
        ByAct { front: out.as_mut_ptr().cast(), width, batch, held: PhantomData }
    }

    /// Activations, each a row.
    pub fn batch(&self) -> usize {
        self.batch
    }

    /// Values in the row of each activation: the weight rows.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Where activation the output of `act` for weight row `first` lies, for a
    /// prefetch: computed without reading or writing, and only within the
    /// output (checked).
    pub fn at(&self, act: usize, first: usize) -> *const f32 {
        assert!(act < self.batch && first < self.width, "inside the output");
        self.front.wrapping_add(act * self.width + first)
    }

    /// Writes `v` as activation `act` outputs for weight rows `first..`.
    ///
    /// # Safety
    ///
    /// No other call writing any of those values may run at the same time.
    pub unsafe fn put(&self, act: usize, first: usize, v: &[f32]) {
        assert!(act < self.batch && first + v.len() <= self.width, "inside the output");
        // SAFETY: the run is inside `out` (checked above), `v` is another
        // slice, and the promise of the caller makes the run this call alone.
        unsafe {
            core::ptr::copy_nonoverlapping(
                v.as_ptr(),
                self.front.add(act * self.width + first),
                v.len(),
            )
        }
    }
}
