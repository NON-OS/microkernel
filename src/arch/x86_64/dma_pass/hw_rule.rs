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

//! The decisions of the hardware side of the boot DMA pass (hw.rs, walk.rs),
//! pure over the registers and tables it reads, so a host test runs them
//! over a fake config space: a function's key, its DMA's requester key, an
//! RMRR as base and length, a map entry in bytes, and where an integrated
//! display's BDSM is read. kernel_proofs::dma_boot.

use super::stolen_rule::{generation, window, Bdsm};

/// Segment, bus and devfn.
pub type Key = (u16, u8, u8);

/// A function's key from its segment, bus, device and function.
pub const fn key(segment: u16, bus: u8, device: u8, function: u8) -> Key {
    (segment, bus, (device << 3) | (function & 7))
}

/// The key of the requester id `r` (segment, bus, device, function) the
/// DMA of function `own` carries, when it is not its own.
pub fn requester(own: Key, r: (u16, u8, u8, u8)) -> Option<Key> {
    let k = key(r.0, r.1, r.2, r.3);
    (k != own).then_some(k)
}

/// An RMRR `[base, end)` as base and length.
pub const fn rmrr((base, end): (u64, u64)) -> (u64, u64) {
    (base, end - base)
}

/// A memory map entry of `pages` 4 KiB pages from `start`, as `[start, end)`.
pub const fn region(start: u64, pages: u64) -> (u64, u64) {
    (start, start.saturating_add(pages.saturating_mul(4096)))
}

/// The stolen memory of display `device`: its BDSM read at 0x5C, or at 0xC0
/// and 0xC4, as its generation keeps it, and its GGC at 0x50.
pub fn stolen(
    device: u16,
    read32: impl Fn(u16) -> Option<u32>,
    read16: impl Fn(u16) -> Option<u16>,
) -> Option<(u64, u64)> {
    let bdsm = match generation(device)? {
        Bdsm::Low => u64::from(read32(0x5C)?),
        Bdsm::Wide => u64::from(read32(0xC0)?) | u64::from(read32(0xC4)?) << 32,
    };
    window(read16(0x50)?, bdsm)
}
