// NONOS Operating System (AGPL-3.0-or-later)
//! The stage's heap over an arena here: every block aligned as asked,
//! inside the arena and clear of every other live block, its contents left
//! alone by the heap while it is held; freed blocks merged so the arena
//! comes back as one block whatever order they are freed in; a request no
//! free block holds refused rather than overlapped; and the arena trimmed
//! in to whole grains.

use crate::heap::*;
use core::alloc::Layout;

struct Arena(Vec<u128>);

impl Arena {
    fn new(bytes: usize) -> Self {
        Self(vec![0; bytes / 16])
    }
    fn heap(&mut self) -> Heap {
        // SAFETY: the arena is owned here and outlives the heap in each test.
        unsafe { Heap::new(self.0.as_mut_ptr() as usize, self.0.len() * 16) }
    }
    fn base(&self) -> usize {
        self.0.as_ptr() as usize
    }
}

fn blocks(h: &Heap) -> Vec<(usize, usize)> {
    let mut out = vec![(0, 0); 4096];
    let n = h.free_blocks(&mut out);
    out.truncate(n);
    out
}

/// xorshift64*, so a failure repeats.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

const RAM: u64 = 0x100_0000_0000;
const RAM_END: u64 = RAM + (24 << 30);
const MIB: u64 = 1 << 20;

mod arena_place;
mod grains;
mod refusals;
mod traffic;
