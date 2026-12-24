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

//! One t8110 DART, programmed as Linux driver programs it
//! (drivers/iommu/apple-dart.c): `reset` refuses a DART firmware locked,
//! turns the translation of every stream off, clears every TTBR, enables the
//! streams, clears and unmasks errors and flushes every stream; `attach`
//! writes the TTBR of a stream before its TCR, then flushes it; `detach` turns
//! it off again. A stream is translated or off, never in bypass. Every wait
//! on the busy bit of the TLB is bounded. Pure over `DartRegs`: tested and
//! fuzzed against a model (userland/apple_proofs).

use super::geometry::{self, Geometry, PAGE};
use super::regs::*;
use super::table::{Space, Stale};
pub use super::unit_types::{DartError, DartRegs, Fault, FLUSH_READS};

pub struct Dart<R: DartRegs> {
    pub(super) regs: R,
    pub geometry: Geometry,
    /// The root each stream is attached to, as this unit attached it.
    attached: [Option<u64>; MAX_STREAMS as usize],
}

impl<R: DartRegs> Dart<R> {
    /// Read the geometry of the DART and reset it: no stream translates after.
    pub fn reset(regs: R) -> Result<Self, DartError> {
        let g = geometry::from_params(regs.read32(PARAMS3), regs.read32(PARAMS4))
            .map_err(DartError::Geometry)?;
        if regs.read32(PROTECT) & PROTECT_TTBR_TCR != 0 {
            return Err(DartError::Locked);
        }
        let dart = Dart { regs, geometry: g, attached: [None; MAX_STREAMS as usize] };
        for sid in 0..g.streams {
            dart.regs.write32(tcr(sid as u8), 0);
            dart.regs.write32(ttbr(sid as u8), 0);
        }
        for word in 0..g.streams.div_ceil(32) {
            dart.regs.write32(enable_word(word), u32::MAX);
        }
        dart.regs.write32(ERROR, dart.regs.read32(ERROR));
        dart.regs.write32(ERROR_MASK, 0);
        for sid in 0..g.streams {
            dart.flush(sid as u8)?;
        }
        Ok(dart)
    }

    fn stream(&self, sid: u8) -> Result<(), DartError> {
        (u32::from(sid) < self.geometry.streams).then_some(()).ok_or(DartError::NoStream(sid))
    }

    /// Invalidate `sid` TLB and wait, boundedly, for the DART to finish.
    pub fn flush(&self, sid: u8) -> Result<(), DartError> {
        self.regs.barrier();
        self.regs.write32(TLB_CMD, tlb_flush(sid));
        for _ in 0..FLUSH_READS {
            if self.regs.read32(TLB_CMD) & TLB_CMD_BUSY == 0 {
                return Ok(());
            }
        }
        Err(DartError::FlushStuck(sid))
    }

    /// Translate stream `sid` through `space`.
    pub fn attach(&mut self, sid: u8, space: &Space) -> Result<(), DartError> {
        self.stream(sid)?;
        let root = space.root;
        if !space.geometry.same_walk(&self.geometry)
            || !root.is_multiple_of(PAGE)
            || root >> (32 + TTBR_SHIFT - 2) != 0
        {
            return Err(DartError::Root);
        }
        let ttbr_value = TTBR_VALID | (((root >> TTBR_SHIFT) as u32) << TTBR_ADDR_FIELD_SHIFT);
        self.regs.barrier();
        self.regs.write32(ttbr(sid), ttbr_value);
        let four = if self.geometry.four_level() { TCR_FOUR_LEVEL } else { 0 };
        self.regs.write32(tcr(sid), TCR_TRANSLATE_ENABLE | four);
        self.attached[usize::from(sid)] = Some(root);
        self.flush(sid)
    }

    /// Stop stream `sid` DMA: its translation off, its TTBR cleared.
    pub fn detach(&mut self, sid: u8) -> Result<(), DartError> {
        self.stream(sid)?;
        self.regs.write32(tcr(sid), 0);
        self.regs.write32(ttbr(sid), 0);
        // Until the flush is done its TLB may hold pages, so `flush_root`
        // still counts it.
        self.flush(sid)?;
        self.attached[usize::from(sid)] = None;
        Ok(())
    }

    /// Flush every stream attached to `root`. One that sticks leaves none of
    /// the others unflushed; the first failure is the answer.
    pub fn flush_root(&self, root: u64) -> Result<(), DartError> {
        let on_root = (0..=u8::MAX).filter(|&s| self.attached[usize::from(s)] == Some(root));
        let mut answer = Ok(());
        for sid in on_root {
            let flushed = self.flush(sid);
            answer = answer.and(flushed);
        }
        answer
    }

    /// The page `stale` names, once every stream attached to the space it
    /// was unmapped from has been flushed: the only way an unmapped page
    /// comes back for reuse. A flush that sticks hands the token back, and
    /// the page stays out of use. A stream detached since was flushed by
    /// its detach.
    pub fn retire(&self, stale: Stale) -> Result<u64, (DartError, Stale)> {
        match self.flush_root(stale.root) {
            Ok(()) => Ok(stale.pa),
            Err(e) => Err((e, stale)),
        }
    }
}
