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

//! The DMA record of the hand-off as it is filled (types/dma.rs): what still
//! masters the bus at the jump, and the range the framebuffer scans out of.
//! The kernel holds it to src/boot/handoff/types/dma_rule.rs. Pure.

use crate::handoff::types::{DmaHandoff, DmaMaster, DMA_FLAG_OVERFLOW, DMA_HANDOFF_MAGIC};

const PAGE: u64 = 4096;

/// An empty record.
pub fn record(preboot: u8) -> DmaHandoff {
    DmaHandoff { magic: DMA_HANDOFF_MAGIC, preboot, ..DmaHandoff::default() }
}

/// List the function of segment 0 at `at`, the address the configuration ports
/// take. A record that is full says so.
pub fn list(rec: &mut DmaHandoff, at: u32, reason: u8) {
    let Some(place) = rec.masters.get_mut(usize::from(rec.count)) else {
        rec.flags |= DMA_FLAG_OVERFLOW;
        return;
    };
    let [_, devfn, bus, _] = at.to_le_bytes();
    *place = DmaMaster { segment: 0, bus, devfn, reason, reserved: [0; 3] };
    rec.count += 1;
}

/// The framebuffer at `base`, `size` bytes, in whole pages: address and
/// length, said only when a display is listed.
pub fn whole_pages((base, size): (u64, u64)) -> Option<(u64, u64)> {
    let end = base.checked_add(size)?.checked_add(PAGE - 1)? & !(PAGE - 1);
    let base = base & !(PAGE - 1);
    Some((base, end - base))
}
