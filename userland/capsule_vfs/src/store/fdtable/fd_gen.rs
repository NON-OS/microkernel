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

//! A handle is its slot under the generation the slot was opened in. A
//! handle was its slot alone: a write through a handle whose file was
//! unlinked by another process, or that the caller kept across a restart
//! of this service, reached whatever file was opened in that slot next, a
//! file of the same process included, as the owner check passed. Every open
//! moves its slot to a new generation, so an older handle names nothing and
//! is refused as a bad handle.

use super::types::Store;

/// The bits of a handle that are its slot.
const SLOT_BITS: u32 = 16;
const SLOT_MASK: u32 = (1 << SLOT_BITS) - 1;
/// A generation stays below 2^13, so a handle stays below those of the
/// toolchain bundles (0x2000_0000) and the packages (0x4000_0000).
pub const GEN_MASK: u16 = 0x1fff;

impl Store {
    /// Start every slot at generation `era`: drawn at start, so a handle a
    /// client kept from before a restart names no handle of this run. The
    /// first open of a slot takes the generation after it, within `GEN_MASK`.
    pub fn begin_fd_era(&mut self, era: u16) {
        self.fd_gens.iter_mut().for_each(|g| *g = era);
    }

    /// The handle of `slot`, opened now under its next generation.
    pub(super) fn next_fd(&mut self, slot: usize) -> u32 {
        let next = self.fd_gens[slot].wrapping_add(1) & GEN_MASK;
        self.fd_gens[slot] = next.max(1);
        (u32::from(self.fd_gens[slot]) << SLOT_BITS) | slot as u32
    }

    /// The slot handle `fd` names, when it is of the slot's generation.
    pub(super) fn slot_of(&self, fd: u32) -> Option<usize> {
        let slot = (fd & SLOT_MASK) as usize;
        let gen = self.fd_gens.get(slot).copied()?;
        (fd >> SLOT_BITS == u32::from(gen)).then_some(slot)
    }
}
