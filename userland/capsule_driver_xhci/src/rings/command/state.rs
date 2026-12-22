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

//! The command ring: its memory, cycle state and enqueue position.

use crate::constants::{COMMAND_RING_TRBS, TRB_BYTES};
use crate::dma::{DmaPool, DmaRegion};
use crate::error::XhciResult;
use crate::trb::builders::link::LinkTrbBuilder;
use crate::trb::write_volatile_at;
pub struct CommandRing {
    pub(super) region: DmaRegion,
    pub(super) cycle: u8,
    pub(super) enqueue_index: usize,
    /// Commands queued that the controller is not known to have consumed
    /// (`retire`).
    pub(super) pending: usize,
    /// The operational registers the ring was programmed into, 0 before
    /// `program_command_ring`; an abort needs CRCR.
    pub(super) op_base: u64,
    /// An abort never stopped the ring: the controller is wedged.
    pub(super) wedged: bool,
}
impl CommandRing {
    pub fn new(pool: &DmaPool) -> XhciResult<Self> {
        let bytes = (COMMAND_RING_TRBS as u64) * (TRB_BYTES as u64);
        let region = pool.alloc(bytes)?;
        region.zero();
        let last_slot_va = region.user_va() + ((COMMAND_RING_TRBS as u64) - 1) * (TRB_BYTES as u64);
        let link =
            LinkTrbBuilder::new().target(region.phys()).toggle_cycle(true).cycle(true).build();
        // SAFETY: the last TRB slot of the ring's own grant, just mapped.
        unsafe { write_volatile_at(last_slot_va, link) };
        Ok(Self { region, cycle: 1, enqueue_index: 0, pending: 0, op_base: 0, wedged: false })
    }
}
