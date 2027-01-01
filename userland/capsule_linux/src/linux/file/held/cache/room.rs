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

//! `Bytes`: the bytes of one held copy, in the heap while they are few and in pages of their
//! own past HEAP_MOST, growing in place inside the pages they have.

/*
 * A linked program or a static library is tens of megabytes, and it is
 * written a few kilobytes at a time. One allocation of the heap that grows
 * that far is moved each time it doubles, and the heap of a run, which also
 * keeps the pages of the installed files it reads, seldom has a free piece of
 * that size. So a copy that passes HEAP_MOST goes to fresh pages of this
 * process. What the copies hold together is held to the quota as before.
 */

use alloc::vec::Vec;
use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};

pub const PAGE: usize = 4096;
/* The most one copy takes of the heap. */
pub const HEAP_MOST: usize = 4 << 20;

/* Where the pages come from: the kernel, or the allocator of a host proof. */
pub trait Source {
    /* `span` fresh zero bytes, whole pages, this process's alone. */
    fn fresh(span: usize) -> Option<*mut u8>;
    /* Gives back the whole of what `fresh(span)` answered. */
    fn back(at: *mut u8, span: usize);
}

/* `len` bytes of the `span` mapped at `at`, which nothing else points into. */
struct Pages<S: Source> {
    at: *mut u8,
    len: usize,
    span: usize,
    from: PhantomData<S>,
}

enum Room<S: Source> {
    Heap(Vec<u8>),
    Pages(Pages<S>),
}

pub struct Bytes<S: Source>(Room<S>);

/* The pages for `len` bytes: half as many again, so a file written in small
 * pieces is moved a few times and not at each. */
pub const fn span_for(len: usize) -> usize {
    len.saturating_add(len / 2).next_multiple_of(PAGE)
}

impl<S: Source> Bytes<S> {
    pub fn new(bytes: Vec<u8>) -> Self {
        Bytes(Room::Heap(bytes))
    }

    /* Grown to `len` bytes, zeros after its end; false, and as it was, when
     * there is no memory for it. Shorter than it is, it stays. */
    pub fn grow(&mut self, len: usize) -> bool {
        let was = self.len();
        if len <= was {
            return true;
        }
        match &mut self.0 {
            Room::Heap(bytes) if len <= HEAP_MOST => {
                let ok = bytes.try_reserve(len - was).is_ok();
                if ok {
                    bytes.resize(len, 0);
                }
                return ok;
            }
            Room::Pages(p) if len <= p.span => {
                p.len = len;
                /* What a cut left past its end reads zero again. */
                self[was..].fill(0);
                return true;
            }
            _ => {}
        }
        let Some(mut next) = Pages::<S>::of(len) else { return false };
        next[..was].copy_from_slice(self);
        self.0 = Room::Pages(next);
        true
    }

    /* Cut to `len` bytes, when it is longer. */
    pub fn cut(&mut self, len: usize) {
        match &mut self.0 {
            Room::Pages(_) if len == 0 => self.0 = Room::Heap(Vec::new()),
            Room::Pages(p) => p.len = p.len.min(len),
            Room::Heap(bytes) => bytes.truncate(len),
        }
    }
}

impl<S: Source> Pages<S> {
    /* Fresh pages for `len` bytes with room to grow, or only just enough. */
    fn of(len: usize) -> Option<Self> {
        let exact = len.checked_next_multiple_of(PAGE)?;
        let (at, span) = [span_for(len), exact]
            .into_iter()
            .find_map(|span| S::fresh(span).map(|at| (at, span)))?;
        Some(Pages { at, len, span, from: PhantomData })
    }
}

impl<S: Source> Drop for Pages<S> {
    fn drop(&mut self) {
        S::back(self.at, self.span);
    }
}

impl<S: Source> Deref for Pages<S> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        // SAFETY: `at` is a mapping of `span >= len` bytes that lives until
        // `self` drops, and it is written only through `deref_mut`.
        unsafe { core::slice::from_raw_parts(self.at, self.len) }
    }
}

impl<S: Source> DerefMut for Pages<S> {
    fn deref_mut(&mut self) -> &mut [u8] {
        // SAFETY: as in `deref`, and `&mut self` is the only borrow.
        unsafe { core::slice::from_raw_parts_mut(self.at, self.len) }
    }
}

impl<S: Source> Deref for Bytes<S> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match &self.0 {
            Room::Heap(bytes) => bytes,
            Room::Pages(pages) => pages,
        }
    }
}

impl<S: Source> DerefMut for Bytes<S> {
    fn deref_mut(&mut self) -> &mut [u8] {
        match &mut self.0 {
            Room::Heap(bytes) => bytes,
            Room::Pages(pages) => pages,
        }
    }
}
