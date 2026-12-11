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

/// What the quarantine holds: runs for good, runs lent until fenced (a
/// run lent twice is held twice), and the frees it swallowed.
#[derive(Default)]
pub(crate) struct Held {
    pub kept: Vec<(u64, u64)>,
    pub lent: Vec<(u64, u64)>,
    pub swallowed: Vec<Swallowed>,
}

pub(crate) const FRAME: u64 = 4096;

impl Held {
    pub(crate) fn meets(&self, start: u64, len: u64) -> bool {
        meets(&self.kept, start, len) || meets(&self.lent, start, len)
    }

    /// The allocator frees `f`: swallowed and recorded if any of it is
    /// held, true then; the free goes ahead otherwise.
    pub(crate) fn swallow(&mut self, f: Swallowed) -> bool {
        if !self.meets(f.start, f.frames.saturating_mul(FRAME)) {
            return false;
        }
        self.swallowed.push(f);
        true
    }

    /// The hold of one lend on `[start, start + len)` ends; the frees no hold
    /// meets any more leave the record, for the caller to make.
    pub(crate) fn release(&mut self, start: u64, len: u64) -> Vec<Swallowed> {
        if let Some(k) = self.lent.iter().position(|&r| r == (start, len)) {
            self.lent.swap_remove(k);
        }
        let mut out = Vec::new();
        let mut k = 0;
        while k < self.swallowed.len() {
            let f = self.swallowed[k];
            if self.meets(f.start, f.frames.saturating_mul(FRAME)) {
                k += 1;
            } else {
                out.push(self.swallowed.swap_remove(k));
            }
        }
        out
    }
}
