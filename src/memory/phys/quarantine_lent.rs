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

//! The releasable side of the quarantine, pure: kernel_proofs::surface_import.
//!
//! A parked lend holds its runs until the next answer of its driver fences the
//! read (dma/import/out_rule.rs). While held, an owner free of a frame
//! in them is swallowed and recorded here. Once the lend is unmapped its
//! hold is released, and every recorded free no other hold still meets is
//! given back, once, as it was asked: one frame, zeroed or not, or a run.

extern crate alloc;

use alloc::vec::Vec;

use super::rule::meets;

/// A free the quarantine swallowed: `frames` frames from `start`, `run`
/// for one freed as a contiguous run, `zero` for one freed zeroed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Swallowed {
    pub start: u64,
    pub frames: u64,
    pub run: bool,
    pub zero: bool,
}

const NONE: Swallowed = Swallowed { start: 0, frames: 0, run: false, zero: false };

/// Frees recorded at most: the record is a fixed array, since it fills
/// inside the free path of the allocator, where nothing may allocate.
pub(crate) const RECORD_MAX: usize = 512;

/// What a free of a held frame came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Swallow {
    /// Nothing of it is held: the free goes ahead.
    Free,
    /// Held, and recorded for a release to make.
    Recorded,
    /// Held with the record full: the frames stay out for good.
    Kept,
}

/// What the quarantine holds: runs for good, runs lent until fenced (a
/// run lent twice is held twice), and the frees it swallowed.
pub(crate) struct Held {
    pub kept: Vec<(u64, u64)>,
    pub lent: Vec<(u64, u64)>,
    pub record: [Swallowed; RECORD_MAX],
    pub recorded: usize,
}

pub(crate) const FRAME: u64 = 4096;

impl Held {
    pub(crate) const fn new() -> Self {
        Held { kept: Vec::new(), lent: Vec::new(), record: [NONE; RECORD_MAX], recorded: 0 }
    }

    pub(crate) fn meets(&self, start: u64, len: u64) -> bool {
        self.top_met(start, len).is_some()
    }

    /// Every run held, kept or lent: each frame a swallowed free gave back
    /// lies in one of them, so the power-off wipe scrubs these.
    pub(crate) fn runs(&self) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.kept.iter().chain(&self.lent).copied()
    }

    /// The last byte of `[start, start + len)` a hold shares, if any.
    pub(crate) fn top_met(&self, start: u64, len: u64) -> Option<u64> {
        let end = start.saturating_add(len);
        let met = self.kept.iter().chain(&self.lent).filter(|&&r| meets(&[r], start, len));
        met.map(|&(s, l)| s.saturating_add(l).min(end).saturating_sub(1)).max()
    }

    /// The allocator frees `f`: swallowed if any of it is held, recorded
    /// while the record has room.
    pub(crate) fn swallow(&mut self, f: Swallowed) -> Swallow {
        if !self.meets(f.start, f.frames.saturating_mul(FRAME)) {
            return Swallow::Free;
        }
        if self.recorded == RECORD_MAX {
            return Swallow::Kept;
        }
        self.record[self.recorded] = f;
        self.recorded += 1;
        Swallow::Recorded
    }

    /// The hold of one lend on `[start, start + len)` ends; the frees no hold
    /// meets any more leave the record, for the caller to make.
    pub(crate) fn release(&mut self, start: u64, len: u64) -> Vec<Swallowed> {
        if let Some(k) = self.lent.iter().position(|&r| r == (start, len)) {
            self.lent.swap_remove(k);
        }
        let mut out = Vec::new();
        let mut k = 0;
        while k < self.recorded {
            let f = self.record[k];
            if self.meets(f.start, f.frames.saturating_mul(FRAME)) {
                k += 1;
            } else {
                out.push(f);
                self.recorded -= 1;
                self.record[k] = self.record[self.recorded];
            }
        }
        out
    }
}
