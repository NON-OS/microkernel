// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Which block writes touch the tools partition (adr/0024), pure, so
//! `kernel_proofs` holds it. The kernel refuses every write that touches
//! it, from every caller: the installers write the disk they install
//! through the driver service, never here (adr/0024, copy).
//! The sectors are the 512-byte sectors of `write`. A disk whose GPT names
//! no tools partition, or more than one (gpt/tools.rs), has no extent and
//! so no guard: nothing is served from such a disk, so a write to it
//! reaches no byte the kernel answers. Availability is all the guard
//! keeps; the integrity of what is served is the chunk check of each read.

/// The sector `write` counts in.
pub(crate) const SECTOR: u64 = 512;

/// Whether a write of `bytes` at sector `lba` touches the tools partition
/// `tools` (first sector, sectors). A write of no bytes counts as one
/// sector, and a sum past 64 bits counts as touching, so nothing that
/// cannot be placed reaches the disk.
pub(crate) fn touches(tools: Option<(u64, u64)>, lba: u64, bytes: usize) -> bool {
    let Some((first, sectors)) = tools else {
        return false;
    };
    let Some(end) = first.checked_add(sectors) else {
        return true;
    };
    let Some(len) = u64::try_from(bytes).ok().map(|b| b.div_ceil(SECTOR).max(1)) else {
        return true;
    };
    let Some(last) = lba.checked_add(len) else {
        return true;
    };
    lba < end && first < last
}
