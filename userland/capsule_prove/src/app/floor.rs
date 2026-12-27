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

//! The floor of the prover in memory and the words for it, said before the
//! person agrees to start: a proof needs about 3 GB free.

use alloc::format;
use alloc::string::String;

/// The heap held while the window is open: the prover peak, and the
/// registry it rebuilds first, freed before the proof starts.
pub const HEAP_MIB: u64 = 2816;
/// What the rest of the machine keeps beside it.
pub const SPARE_MIB: u64 = 256;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Memory {
    /// The heap of the prover is held.
    Held,
    /// The machine has this much free, below the floor.
    Short(u64),
    /// The machine has the floor free, but the heap did not map.
    Unmapped,
    /// The kernel did not say how much is free.
    Unknown,
}

/// The floor the machine must have free: the heap and what it keeps beside.
pub const FLOOR_MIB: u64 = HEAP_MIB + SPARE_MIB;

/// Whether the prover's heap is held, and the floor in words.
pub fn memory_line(m: Memory) -> (bool, String) {
    match m {
        Memory::Held => (
            true,
            format!("Memory: {HEAP_MIB} MiB held; a proof needs {FLOOR_MIB} MiB free, about 3 GB"),
        ),
        Memory::Short(free) => (
            false,
            format!("Memory: {free} MiB free; a proof needs {FLOOR_MIB} MiB, about 3 GB, for a 2.6 GB peak"),
        ),
        Memory::Unmapped => (false, format!("Memory: {HEAP_MIB} MiB free but not mappable")),
        Memory::Unknown => (false, "Memory: the kernel did not say how much is free".into()),
    }
}

/// The foot before Enter: what agreeing starts, and what it takes.
pub const READY: &[u8] = b"Enter proves to this verifier, using about 3 GB of memory. Esc closes.";
