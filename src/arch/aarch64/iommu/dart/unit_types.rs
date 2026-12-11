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

//! What a DART unit (unit.rs) reads and writes through, and what it reports.

use super::geometry;
use super::regs::Reg;

pub trait DartRegs {
    fn read32(&self, r: Reg) -> u32;
    fn write32(&self, r: Reg, value: u32);
    /// Order every store to the page tables before the next register write,
    /// so the walk of the DART, which is coherent, sees them (Linux `writel`
    /// carries the same store barrier before each register write).
    fn barrier(&self);
}

/// Reads of the busy bit before a TLB flush counts as stuck. Linux allows
/// 100 µs, polling each microsecond; a register read takes far less, so
/// this bound is at least as long.
pub const FLUSH_READS: u32 = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DartError {
    /// Firmware locked the TTBRs and TCRs until the next reset of the chip.
    Locked,
    Geometry(geometry::Refused),
    /// A stream the DART does not have.
    NoStream(u8),
    /// A root table an address the TTBR cannot hold, or of another geometry.
    Root,
    /// The TLB stayed busy after a flush of this stream.
    FlushStuck(u8),
}

/// A fault the DART recorded: the stream, its code and the device address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fault {
    pub stream: u8,
    pub code: u16,
    pub iova: u64,
}
