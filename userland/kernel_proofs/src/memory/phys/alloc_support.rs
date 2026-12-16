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

//! A frame allocator state over a bitmap on the heap, a lock that is a plain
//! borrow, and a seeded generator: what the allocator tests share.

use super::{allocator::Hold, types::AllocatorState};

pub(super) const BASE: u64 = 0x10_0000;
pub(super) const PAGE: u64 = 4096;

/// An allocator state of `len` frames from `BASE`, every frame free.
pub(super) struct Map {
    _bytes: Vec<u8>,
    pub s: AllocatorState,
}

impl Map {
    pub fn new(len: usize) -> Self {
        let mut bytes = vec![0xA5u8; len.div_ceil(8) + 1];
        let mut s = AllocatorState::new();
        s.frame_start = BASE;
        s.frame_count = len;
        s.usable_frames = len;
        s.bitmap_ptr = bytes.as_mut_ptr();
        s.bitmap_bytes = bytes.len();
        if let Some(mut b) = s.bits() {
            b.zero();
        }
        Map { _bytes: bytes, s }
    }

    /// A map of `used.len()` frames, frame `i` in use when `used[i]`.
    pub fn of(used: &[bool]) -> Self {
        let mut m = Map::new(used.len());
        for (i, &u) in used.iter().enumerate() {
            if u {
                m.set(i);
            }
        }
        m
    }

    pub fn set(&mut self, i: usize) {
        if let Some(mut b) = self.s.bits() {
            b.set(i);
        }
    }

    pub fn clear(&mut self, i: usize) {
        if let Some(mut b) = self.s.bits() {
            b.clear(i);
        }
    }

    /// Frame by frame, whether it is in use.
    pub fn used(&mut self) -> Vec<bool> {
        match self.s.bits() {
            Some(b) => (0..b.len()).map(|i| b.test(i)).collect(),
            None => Vec::new(),
        }
    }

    /// The free frames counted bit by bit, as `count_free_bits` counted them.
    pub fn recount(&mut self) -> usize {
        self.used().iter().filter(|&&u| !u).count()
    }

    pub fn addr(i: usize) -> u64 {
        BASE + i as u64 * PAGE
    }
}

pub(super) type Meddle<'m> = Box<dyn FnMut(usize, &mut Map) + 'm>;
/// The lock as a borrow of the map: `meddle` runs before every hold, as
/// another CPU would between two holds, and each `between` is recorded.
pub(super) struct Host<'m> {
    pub m: &'m mut Map,
    pub holds: usize,
    pub betweens: Vec<u32>,
    pub meddle: Meddle<'m>,
}

impl<'m> Host<'m> {
    pub fn new(m: &'m mut Map) -> Self {
        Host { m, holds: 0, betweens: Vec::new(), meddle: Box::new(|_, _| {}) }
    }
}

impl Hold for Host<'_> {
    fn hold<R>(&mut self, f: impl FnOnce(&mut AllocatorState) -> R) -> R {
        self.holds += 1;
        (self.meddle)(self.holds, self.m);
        f(&mut self.m.s)
    }

    fn between(&mut self, stretch: u32) {
        self.betweens.push(stretch);
    }
}

/// xorshift64: the same sequence for every seed, on every host.
pub(super) struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}
