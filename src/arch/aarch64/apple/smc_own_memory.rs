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

//! What the SMC gets when its RTKit asks for a buffer: nothing. No IOMMU
//! stands before the SMC (no DART of the M5 ADT names it), so memory of this
//! machine would be open to it unconfined; a request for some is refused,
//! and with it the session. A buffer at an address the SMC names itself is its
//! own memory and is agreed to, unless it touches the RAM of the machine.
//! It is answered with that address. m1n1 (src/rtkit.c at e7183b642483) and
//! Linux (rtkit.c, macsmc.c, AsahiLinux/linux at 7ca6b7fb9274) send no answer
//! for such a buffer, nor is one sent to MTP (mtp_sram.rs). The answer stays
//! here until the SMC of an M5 was seen to start without it.
//! The kernel neither maps nor reads those buffers. Pure.

use super::rtkit_session::Buffers;

#[derive(Clone, Copy, Debug)]
pub struct OwnMemory {
    /// The RAM of the machine, from its first byte to one past its last.
    ram: (u64, u64),
}

impl OwnMemory {
    /// On a machine with the RAM `regions`, each a base and a size. The holes
    /// between them count as RAM, and with none given so does everything.
    pub fn beside(regions: impl Iterator<Item = (u64, u64)>) -> Self {
        let ram = regions
            .filter(|r| r.1 != 0)
            .map(|(base, size)| (base, base.saturating_add(size)))
            .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
        OwnMemory { ram: ram.unwrap_or((0, u64::MAX)) }
    }
}

impl OwnMemory {
    /// Whether `bytes` at `at`, one at least, touch no RAM.
    pub fn clear_of_ram(&self, at: u64, bytes: u64) -> bool {
        at.checked_add(bytes.max(1)).is_some_and(|end| end <= self.ram.0 || at >= self.ram.1)
    }
}

impl Buffers for OwnMemory {
    fn give(&mut self, _endpoint: u8, bytes: u64, at: Option<u64>) -> Option<u64> {
        // One of no bytes still names an address, and that is not to be RAM.
        at.filter(|&at| self.clear_of_ram(at, bytes))
    }
}
