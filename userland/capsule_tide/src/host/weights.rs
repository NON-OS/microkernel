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
//! The memory the weights of a held model are read into: a room of their
//! own, taken out of the heap of the class the moment it is backed
//! (heap_back.rs), before any other block lands in it, and used by weights
//! alone. A block another part of the engine keeps past a model (the
//! tables of the service and the host grow while one is open) then lands
//! in the heap beside the room, never inside it, so the next model of the
//! class finds the room whole once the last is dropped. With no room (no
//! class carried, or no block for it) the weights take the heap, as
//! before; a model the room has no place for does too.

use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::ops::Deref;
use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use tide_abi::errno;

pub const PAGE: usize = 4096;
/// The most free runs the room keeps apart: one more than the models it
/// may hold at once, since each model given back adds at most one run.
const RUNS: usize = 16;

/// The free runs of the room, (offset, bytes) in pages, in order of
/// offset, none touching the next. A run is taken from the first with
/// room; one given back joins the runs it touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Runs {
    free: [(usize, usize); RUNS],
    count: usize,
    held: usize,
}

impl Runs {
    pub const fn none() -> Runs {
        Runs { free: [(0, 0); RUNS], count: 0, held: 0 }
    }

    /// One free run of `len` bytes, whole pages.
    pub const fn of(len: usize) -> Runs {
        let mut r = Runs::none();
        let len = len / PAGE * PAGE;
        if len > 0 {
            r.free[0] = (0, len);
            r.count = 1;
        }
        r
    }

    /// The offset of `len` bytes, rounded up to pages, from the first run
    /// with room; None when none has it, or when the room holds as many
    /// models as it can keep apart.
    pub fn take(&mut self, len: usize) -> Option<usize> {
        let len = len.max(1).checked_next_multiple_of(PAGE)?;
        if self.held + 1 >= RUNS {
            return None;
        }
        let i = self.free[..self.count].iter().position(|&(_, n)| n >= len)?;
        let (at, n) = self.free[i];
        if n == len {
            self.free.copy_within(i + 1..self.count, i);
            self.count -= 1;
            self.free[self.count] = (0, 0);
        } else {
            self.free[i] = (at + len, n - len);
        }
        self.held += 1;
        Some(at)
    }

    /// Gives back the `len` bytes at `at` a `take` of `len` answered.
    pub fn give(&mut self, at: usize, len: usize) {
        let len = len.max(1).next_multiple_of(PAGE);
        let i = self.free[..self.count].partition_point(|&(a, _)| a < at);
        let before = i > 0 && self.free[i - 1].0 + self.free[i - 1].1 == at;
        let after = i < self.count && at + len == self.free[i].0;
        match (before, after) {
            (true, true) => {
                self.free[i - 1].1 += len + self.free[i].1;
                self.free.copy_within(i + 1..self.count, i);
                self.count -= 1;
                self.free[self.count] = (0, 0);
            }
            (true, false) => self.free[i - 1].1 += len,
            (false, true) => self.free[i] = (at, len + self.free[i].1),
            (false, false) => {
                // A run of its own: there is a slot, since the runs number
                // at most one more than the models held, and this was one.
                self.free.copy_within(i..self.count, i + 1);
                self.free[i] = (at, len);
                self.count += 1;
            }
        }
        self.held -= 1;
    }

    /// The largest free run, in bytes.
    pub fn largest(&self) -> usize {
        self.free[..self.count].iter().map(|&(_, n)| n).max().unwrap_or(0)
    }
}

/// The room of the weights: its base, once handed, and its runs.
pub struct Room {
    base: AtomicUsize,
    len: AtomicUsize,
    busy: AtomicBool,
    runs: UnsafeCell<Runs>,
}

// SAFETY: the runs are read and written only while `busy` is held
// (`with`), and the base is an atomic; the bytes of the room are lent out
// as `Weights`, each range to one holder at a time.
unsafe impl Sync for Room {}

/// The room of this capsule, handed by heap_back.rs when it backs a class.
pub static ROOM: Room = Room::new();

impl Room {
    pub const fn new() -> Room {
        Room {
            base: AtomicUsize::new(0),
            len: AtomicUsize::new(0),
            busy: AtomicBool::new(false),
            runs: UnsafeCell::new(Runs::none()),
        }
    }

    fn with<T>(&self, f: impl FnOnce(&mut Runs) -> T) -> T {
        while self.busy.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_err()
        {
            core::hint::spin_loop();
        }
        // SAFETY: `busy` is held, so no other borrow of the runs lives.
        let out = f(unsafe { &mut *self.runs.get() });
        self.busy.store(false, Ordering::Release);
        out
    }

    /// Makes the `len` bytes at `base` the room, once; false when a room
    /// was handed already.
    ///
    /// # Safety
    /// `base` must point at `len` bytes of writable memory of this process,
    /// page aligned, that nothing else reads or writes and that live for
    /// the rest of the run.
    pub unsafe fn hand(&self, base: *mut u8, len: usize) -> bool {
        if base.is_null()
            || self
                .base
                .compare_exchange(0, base as usize, Ordering::AcqRel, Ordering::Relaxed)
                .is_err()
        {
            return false;
        }
        self.with(|r| *r = Runs::of(len));
        self.len.store(len / PAGE * PAGE, Ordering::Release);
        true
    }

    /// The bytes of the room, none before it is handed.
    pub fn bytes(&self) -> usize {
        self.len.load(Ordering::Acquire)
    }

    /// The largest run free, in bytes.
    pub fn largest(&self) -> usize {
        self.with(|r| r.largest())
    }

    /// `span` zero bytes of the room, or None when it has no run for them.
    fn take(&'static self, span: usize) -> Option<Weights> {
        let base = self.base.load(Ordering::Acquire);
        if base == 0 {
            return None;
        }
        let off = self.with(|r| r.take(span))?;
        let at = (base + off) as *mut u8;
        // SAFETY: the run of `span` bytes (rounded to pages) at `off` lies in
        // the room, which `hand` vouches for, and `take` lends it to no one
        // else until it is given back by the drop of these weights. The old
        // bytes of an earlier model are cleared, as a fresh heap block is.
        unsafe { core::ptr::write_bytes(at, 0, span) };
        Some(Weights::Room { room: self, at, len: span })
    }
}

/// The weights of a held model: a run of the room, or a block of the heap.
pub enum Weights {
    Room { room: &'static Room, at: *mut u8, len: usize },
    Heap(Vec<u8>),
}

impl Weights {
    /// Whether they lie in the room, out of the heap others use.
    pub fn in_room(&self) -> bool {
        matches!(self, Weights::Room { .. })
    }
}

impl Deref for Weights {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            // SAFETY: the run of `len` bytes is lent to these weights until
            // they drop, and written only through `as_mut`.
            Weights::Room { at, len, .. } => unsafe { core::slice::from_raw_parts(*at, *len) },
            Weights::Heap(bytes) => bytes,
        }
    }
}

impl core::ops::DerefMut for Weights {
    fn deref_mut(&mut self) -> &mut [u8] {
        match self {
            // SAFETY: as in `deref`, and `&mut self` is the only borrow.
            Weights::Room { at, len, .. } => unsafe { core::slice::from_raw_parts_mut(*at, *len) },
            Weights::Heap(bytes) => bytes,
        }
    }
}

impl Drop for Weights {
    fn drop(&mut self) {
        if let Weights::Room { room, at, len } = *self {
            let off = at as usize - room.base.load(Ordering::Acquire);
            room.with(|r| r.give(off, len));
        }
    }
}

/// `span` zero bytes in the room of this capsule, or in the heap when the
/// room has no run for them; ENOMEM when neither has: a second program
/// that opens a model there is room for once is told so, and the engine
/// goes on for the first.
pub fn room_for(span: u64) -> Result<Weights, i32> {
    room_in(&ROOM, span)
}

/// `room_for` with the room given.
pub fn room_in(room: &'static Room, span: u64) -> Result<Weights, i32> {
    let span = usize::try_from(span).map_err(|_| errno::ENOMEM)?;
    if let Some(w) = room.take(span) {
        return Ok(w);
    }
    let mut file = Vec::new();
    file.try_reserve_exact(span).map_err(|_| errno::ENOMEM)?;
    file.resize(span, 0);
    Ok(Weights::Heap(file))
}
