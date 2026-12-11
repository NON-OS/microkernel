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

//! DMA map `fail`: logs the failed stage and error of an `MkDmaMap`, with
//! free-frame figures on an allocation failure, and returns the error.

use super::super::types::{DmaMapError, DmaMapResult};

pub(super) fn fail(stage: &str, error: DmaMapError) -> Result<DmaMapResult, DmaMapError> {
    if stage == "alloc" && error == DmaMapError::NoMemory {
        let mut l = crate::sys::serial::Line::new();
        l.str(b"[DMA] free-frames=").dec(crate::memory::phys::total_free_frames() as u64);
        l.str(b" max-run=").dec(crate::memory::phys::largest_free_run() as u64).end();
        super::super::pool::say_low32();
    }
    crate::sys::serial::println(match (stage, error) {
        ("validate", DmaMapError::BadLengthForClass) => b"[DMA] validate bad-length-class",
        ("validate", DmaMapError::BadLength) => b"[DMA] validate bad-length",
        ("validate", DmaMapError::NotClaimed) => b"[DMA] validate not-claimed",
        ("validate", DmaMapError::StaleEpoch) => b"[DMA] validate stale-epoch",
        ("validate", DmaMapError::UnknownDevice) => b"[DMA] validate unknown-device",
        ("alloc", DmaMapError::NoMemory) => b"[DMA] alloc no-memory",
        ("install", DmaMapError::NoVaSpace) => b"[DMA] install no-va-space",
        ("install", DmaMapError::MapFailed) => b"[DMA] install map-failed",
        (_, DmaMapError::Above4G) => b"[DMA] 32-bit device: no address below 4GB, refused",
        ("confine", _) => b"[DMA] confine: the capsule's domain would not map it",
        _ => b"[DMA] map failed",
    });
    Err(error)
}
