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

//! The entry of the DMA record that names the controller this loader was read
//! through. It narrows what the kernel lets go unconfined, so it is left out
//! whenever it would not be sure: with no such controller (a network start),
//! one that is no mass-storage controller (a USB stick), an Intel VMD, whose
//! disks the kernel finds behind it under places of their own, one already
//! listed since it did not stop, and a full record. Pure over the reads of
//! configuration space.

use super::dma_record::list;
use super::vmd::is_intel_vmd;
use crate::handoff::types::{DmaHandoff, DMA_REASON_BOOT_DISK};

const CLASS: u32 = 0x08;
const MASS_STORAGE: u32 = 0x01;

/// The address the configuration ports take for a function, None outside
/// segment 0 or for numbers no function has.
pub fn address(segment: usize, bus: usize, device: usize, function: usize) -> Option<u32> {
    let holds = segment == 0 && bus < 256 && device < 32 && function < 8;
    holds.then_some(1 << 31 | (bus as u32) << 16 | (device as u32) << 11 | (function as u32) << 8)
}

/// Name `at` as the boot disk in `rec`, already filled with what still masters
/// the bus.
pub fn list_boot_disk(rec: &mut DmaHandoff, read: &mut impl FnMut(u32) -> u32, at: Option<u32>) {
    let Some(at) = at else { return };
    let id = read(at);
    if id & 0xFFFF == 0xFFFF || is_intel_vmd(id) || read(at | CLASS) >> 24 != MASS_STORAGE {
        return;
    }
    let [_, devfn, bus, _] = at.to_le_bytes();
    let used = usize::from(rec.count);
    if used < rec.masters.len()
        && !rec.masters[..used].iter().any(|m| (m.bus, m.devfn) == (bus, devfn))
    {
        list(rec, at, DMA_REASON_BOOT_DISK);
    }
}
