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

//! The kernel's page-table pool as a book, pure: 2 MiB blocks of 512 table
//! frames, each frame free or in use. A frame is handed out only from a
//! block the book holds; when every block is full the book asks for one
//! more, and when it holds as many as it may it refuses: a page table is
//! never taken from anywhere else (table_pool.rs). kernel_proofs::table_pool.

/// Table frames in one block.
pub const FRAMES: usize = 512;
/// One block: 2 MiB, aligned to 2 MiB.
pub const BLOCK: u64 = 2 << 20;
/// The most blocks the book holds: 128 MiB of page tables.
pub const MAX_BLOCKS: usize = 64;

const WORDS: usize = FRAMES / 64;

/// What `take` answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    /// A free table frame, now in use.
    Frame(u64),
    /// Every block is in use and there is room for one more.
    Grow,
    /// Every block is in use and the book holds all it may.
    Full,
}

pub struct Book {
    blocks: [u64; MAX_BLOCKS],
    used: [[u64; WORDS]; MAX_BLOCKS],
    count: usize,
}

impl Book {
    pub const fn new() -> Self {
        Book { blocks: [0; MAX_BLOCKS], used: [[0; WORDS]; MAX_BLOCKS], count: 0 }
    }

    pub fn take(&mut self) -> Taken {
        for b in 0..self.count {
            if let Some(w) = self.used[b].iter().position(|&w| w != u64::MAX) {
                let bit = (!self.used[b][w]).trailing_zeros() as usize;
                self.used[b][w] |= 1 << bit;
                return Taken::Frame(self.blocks[b] + ((w * 64 + bit) as u64) * 4096);
            }
        }
        if self.count < MAX_BLOCKS {
            Taken::Grow
        } else {
            Taken::Full
        }
    }

    /// Hold the block at `base`; false when it is not 2 MiB aligned, is held
    /// already, or there is no room.
    pub fn add(&mut self, base: u64) -> bool {
        let fresh = base % BLOCK == 0 && !self.blocks[..self.count].contains(&base);
        if !fresh || self.count == MAX_BLOCKS {
            return false;
        }
        self.blocks[self.count] = base;
        self.used[self.count] = [0; WORDS];
        self.count += 1;
        true
    }

    /// The block and bit of a table frame the book holds.
    fn place(&self, pa: u64) -> Option<(usize, usize, usize)> {
        let b = self.blocks[..self.count].iter().position(|&s| s <= pa && pa < s + BLOCK)?;
        let at = pa - self.blocks[b];
        (at % 4096 == 0).then_some((b, (at / 4096) as usize / 64, (at / 4096) as usize % 64))
    }

    /// Whether `pa` is a table frame the book holds, in use or not.
    pub fn holds(&self, pa: u64) -> bool {
        self.place(pa).is_some()
    }

    /// `pa` back to the pool; false for a frame the book does not hold or one
    /// not in use.
    pub fn give(&mut self, pa: u64) -> bool {
        let Some((b, w, bit)) = self.place(pa) else { return false };
        let in_use = self.used[b][w] & (1 << bit) != 0;
        self.used[b][w] &= !(1 << bit);
        in_use
    }

    /// The blocks held, base addresses.
    pub fn blocks(&self) -> &[u64] {
        &self.blocks[..self.count]
    }
}

/// The 2 MiB-aligned block inside a run of `frames` 4 KiB frames from
/// `start`, and the head and tail of the run around it, base and frames
/// each; None when the run holds no whole block.
pub fn carve(start: u64, frames: u64) -> Option<(u64, (u64, u64), (u64, u64))> {
    let end = start.checked_add(frames.checked_mul(4096)?)?;
    let base = start.checked_add(BLOCK - 1)? & !(BLOCK - 1);
    let top = base.checked_add(BLOCK).filter(|&t| t <= end)?;
    Some((base, (start, (base - start) / 4096), (top, (end - top) / 4096)))
}
