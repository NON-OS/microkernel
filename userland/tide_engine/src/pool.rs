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
//! The engine has no threads of its own: whoever runs it hands it a pool.
//! Work is always split by output, each element computed whole by one
//! worker, so the number of workers never changes a result.

pub trait Pool: Sync {
    /// Calls `f(i, chunk)` once for every `chunk_len`-sized chunk of `data`
    /// (the last may be shorter), in any order and on any worker.
    fn chunks(&self, data: &mut [f32], chunk_len: usize, f: &(dyn Fn(usize, &mut [f32]) + Sync));
}

/// Every chunk in turn on the thread of the caller.
pub struct Serial;

impl Pool for Serial {
    fn chunks(&self, data: &mut [f32], chunk_len: usize, f: &(dyn Fn(usize, &mut [f32]) + Sync)) {
        data.chunks_mut(chunk_len).enumerate().for_each(|(i, c)| f(i, c));
    }
}

/// The `*mut` to the front of an item slice, shared with the workers.
struct Items<T>(*mut T);

// SAFETY: `each` hands each worker a distinct item through it, and items
// may move between threads (`T: Send`).
unsafe impl<T: Send> Sync for Items<T> {}

/// Calls `f(i, &mut items[i])` once for every item, spread over `pool` workers.
/// The item of each worker is the one at the same index as its chunk of a
/// one-per-item marker slice, so two workers never hold the same item.
pub fn each<T: Send>(pool: &dyn Pool, items: &mut [T], f: &(dyn Fn(usize, &mut T) + Sync)) {
    let mut marks = alloc::vec![0f32; items.len()];
    let front = marks.as_ptr() as usize;
    let base = Items(items.as_mut_ptr());
    let base = &base;
    pool.chunks(&mut marks, 1, &|_, mark| {
        let at = (mark.as_ptr() as usize - front) / core::mem::size_of::<f32>();
        // SAFETY: `mark` is a distinct one-element chunk of `marks`, whose
        // length is `items.len()`, so `at` is in bounds and no other worker
        // holds the same index while this one does.
        f(at, unsafe { &mut *base.0.add(at) })
    });
}
