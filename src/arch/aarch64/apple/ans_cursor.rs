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

//! Where the next completion of a ring is read. A completion is 16 bytes
//! (NVMe 2.0, 4.2.1): the result in dword 0, the tag at byte 12, the phase in
//! bit 0 of the half word at byte 14 and the status above it. A new ring is
//! zeroed and its first pass carries phase 1.

use super::ans_regs::AnsPort;

pub(super) struct Completion {
    pub result: u32,
    pub id: u16,
    pub status: u16,
}

/// The slot the next completion is read from, and the phase it will carry.
pub(super) struct Cursor {
    head: u16,
    phase: u16,
    depth: u16,
}

impl Cursor {
    pub(super) const fn new(depth: u16) -> Self {
        Cursor { head: 0, phase: 1, depth }
    }

    pub(super) fn head(&self) -> u16 {
        self.head
    }

    /// The completion in the slot, if its phase says it is new.
    pub(super) fn read<P: AnsPort>(&self, p: &P, ring: u64) -> Option<Completion> {
        let slot = ring + 16 * u64::from(self.head);
        let status = p.load16(slot + 14);
        if status & 1 != self.phase {
            return None;
        }
        p.acquire();
        let (mut result, mut id) = ([0; 4], [0; 2]);
        p.load(slot, &mut result);
        p.load(slot + 12, &mut id);
        Some(Completion { result: u32::from_le_bytes(result), id: u16::from_le_bytes(id), status })
    }

    pub(super) fn advance(&mut self) {
        self.head += 1;
        if self.head == self.depth {
            self.head = 0;
            self.phase ^= 1;
        }
    }
}
