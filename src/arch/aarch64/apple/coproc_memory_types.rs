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

//! What the memory of a coprocessor (coproc_memory.rs) is built from.

/// A DART page: the least a run is.
pub const RUN: u64 = 16 * 1024;
/// Runs one coprocessor holds: the four buffers of RTKit and those of its driver.
pub const RUNS_MAX: usize = 8;

/// The translation domain of the coprocessor.
pub trait DmaSpace {
    fn map(&mut self, iova: u64, pa: u64, len: u64) -> Mapped;
    fn unmap(&mut self, iova: u64, len: u64) -> bool;
}

/// Physical memory for runs: `len` bytes, RUN aligned and zeroed, and its
/// return, zeroed again before it is freed.
pub trait DmaFrames {
    fn take(&mut self, len: u64) -> Option<u64>;
    /// Put `bytes` at the start of the run at `pa`, which holds them and is
    /// not mapped yet.
    fn write(&mut self, pa: u64, bytes: &[u8]);
    fn give_back(&mut self, pa: u64, len: u64);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub iova: u64,
    pub pa: u64,
    pub len: u64,
}

/// How a map ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mapped {
    Yes,
    /// Refused with nothing mapped.
    No,
    /// Failed with pages the device may still reach.
    Stranded,
}
