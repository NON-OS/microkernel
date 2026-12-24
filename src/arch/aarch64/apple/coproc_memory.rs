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

//! The memory the RTKit of a coprocessor asks for (rtkit_session.rs `Buffers`),
//! given through its IOMMU and taken back when its session stops.
//!
//! The address of the coprocessor is not trusted. One it asks for is used only
//! if it is 16 KiB aligned, its whole run lies in the coprocessor window
//! and clear of every run already given; otherwise the run goes at the
//! lowest free address of the window. Sizes round up to 16 KiB, the DART
//! page, and the memory is zeroed before it is mapped. At stop every run is
//! unmapped, then zeroed and freed; a run whose unmap fails is kept, never
//! freed, since the coprocessor may still reach it, and so is one whose map
//! failed partway. The driver of the coprocessor may lend it a file the same
//! way (`lend`). Pure over `DmaSpace` and `DmaFrames`.

pub use super::coproc_memory_types::*;
use super::rtkit_session::Buffers;

pub struct CoprocMemory<S: DmaSpace, F: DmaFrames> {
    pub space: S,
    pub frames: F,
    /// The device addresses the coprocessor may be given, `[start, end)`.
    window: (u64, u64),
    runs: [Option<Run>; RUNS_MAX],
    /// Maps that failed leaving their run reachable; each is kept as a run.
    pub stranded: usize,
}

impl<S: DmaSpace, F: DmaFrames> CoprocMemory<S, F> {
    /// None for a window with no whole run in it. Address 0 is never given:
    /// RTKit reads it as "the application processor chooses".
    pub fn new(space: S, frames: F, window: (u64, u64)) -> Option<Self> {
        let start = window.0.max(RUN).checked_next_multiple_of(RUN)?;
        let end = window.1 & !(RUN - 1);
        (start < end).then_some(Self {
            space,
            frames,
            window: (start, end),
            runs: [None; RUNS_MAX],
            stranded: 0,
        })
    }

    pub fn runs(&self) -> impl Iterator<Item = Run> + '_ {
        self.runs.iter().flatten().copied()
    }

    /// `[iova, iova + len)` lies in the window and clear of every run.
    fn free_at(&self, iova: u64, len: u64) -> bool {
        let Some(end) = iova.checked_add(len) else { return false };
        iova.is_multiple_of(RUN)
            && iova >= self.window.0
            && end <= self.window.1
            && self.runs().all(|r| end <= r.iova || r.iova + r.len <= iova)
    }

    /// The lowest address of the window where `len` fits.
    fn lowest(&self, len: u64) -> Option<u64> {
        let mut at = self.window.0;
        while at.checked_add(len)? <= self.window.1 {
            if self.free_at(at, len) {
                return Some(at);
            }
            let past = self.runs().filter(|r| r.iova + r.len > at).map(|r| r.iova + r.len).min()?;
            at = past;
        }
        None
    }

    /// The device address of a run that starts with `bytes`, zero past them.
    /// Written before it is mapped, and kept until `stop`: when the
    /// coprocessor has read it is not known.
    pub fn lend(&mut self, bytes: &[u8]) -> Option<u64> {
        self.run(bytes.len() as u64, None, bytes)
    }

    /// A run of at least `len` bytes, starting with `bytes`, at `at` when it
    /// may lie there, else at the lowest free address; its device address.
    fn run(&mut self, len: u64, at: Option<u64>, bytes: &[u8]) -> Option<u64> {
        let len = len.checked_next_multiple_of(RUN).filter(|&l| l > 0)?;
        let slot = self.runs.iter().position(Option::is_none)?;
        let iova = match at {
            Some(a) if self.free_at(a, len) => a,
            _ => self.lowest(len)?,
        };
        let pa = self.frames.take(len)?;
        self.frames.write(pa, bytes);
        match self.space.map(iova, pa, len) {
            Mapped::Yes => {}
            Mapped::No => {
                self.frames.give_back(pa, len);
                return None;
            }
            // The coprocessor may reach it: the run is kept, its address
            // never given again and its memory freed only once `stop`
            // unmaps it.
            Mapped::Stranded => {
                self.runs[slot] = Some(Run { iova, pa, len });
                self.stranded += 1;
                return None;
            }
        }
        self.runs[slot] = Some(Run { iova, pa, len });
        Some(iova)
    }

    /// Unmap every run, then zero and free its memory. How many runs had to
    /// be kept because their unmap failed.
    pub fn stop(&mut self) -> usize {
        let mut kept = 0;
        for slot in self.runs.iter_mut() {
            let Some(r) = *slot else { continue };
            if self.space.unmap(r.iova, r.len) {
                self.frames.give_back(r.pa, r.len);
                *slot = None;
            } else {
                kept += 1;
            }
        }
        kept
    }
}

impl<S: DmaSpace, F: DmaFrames> Buffers for CoprocMemory<S, F> {
    fn give(&mut self, _endpoint: u8, bytes: u64, at: Option<u64>) -> Option<u64> {
        self.run(bytes, at, &[])
    }
}
