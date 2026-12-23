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

//! Whether the loader can leave through the new page tables: its own code and
//! stack must stay where they are across the CR3 write, and the kernel must
//! find its entry, its stack and the handoff. A fault there has no handler, so
//! it is asked while boot services can still say why. Pure (walk.rs).

use super::constants::PAGE_SIZE;
use super::walk::{walk, Reached};

/// How far each side of the stack pointer the last steps may use.
pub const STACK_ROOM: u64 = 64 * 1024;

pub struct Leaving {
    /// CR4.LA57: the CPU walks five levels, and the new tables have four.
    pub five_level: bool,
    /// The image of the loader as the firmware placed it, base and size.
    pub image: (u64, u64),
    /// The stack pointer of the loader.
    pub stack: u64,
    pub entry: u64,
    pub kernel_stack: u64,
    pub handoff: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stays {
    FiveLevel,
    Image,
    Stack,
    Entry,
    Handoff,
}

impl Stays {
    /// For the person at the machine; the refusal screen adds what to do.
    pub const fn words(self) -> &'static str {
        match self {
            Self::FiveLevel => "Memory layout: the firmware runs with 5-level paging",
            Self::Image => "Memory layout: the firmware put the loader out of reach",
            Self::Stack => "Memory layout: the firmware put the stack out of reach",
            Self::Entry => "Memory layout: the kernel entry is not mapped to run",
            Self::Handoff => "Memory layout: the kernel cannot reach the handoff",
        }
    }
}

impl Leaving {
    pub fn check(&self, entry: &impl Fn(u64, usize) -> u64, root: u64) -> Result<(), Stays> {
        if self.five_level {
            return Err(Stays::FiveLevel);
        }
        let at = |virt| walk(entry, root, virt);
        let stays = |base: u64, len: u64, allows: fn(Reached) -> bool| {
            let Some(end) = base.checked_add(len) else { return false };
            let mut page = base & !(PAGE_SIZE - 1);
            while page < end {
                if !at(page).is_some_and(|r| r.phys == page && allows(r)) {
                    return false;
                }
                page += PAGE_SIZE;
            }
            len != 0
        };
        if !stays(self.image.0, self.image.1, |r| r.runs && r.writable) {
            return Err(Stays::Image);
        }
        let low = self.stack.saturating_sub(STACK_ROOM);
        if !stays(low, 2 * STACK_ROOM, |r| r.writable) {
            return Err(Stays::Stack);
        }
        if !at(self.entry).is_some_and(|r| r.runs) {
            return Err(Stays::Entry);
        }
        let writable = |virt: u64| at(virt).is_some_and(|r| r.writable);
        if !writable(self.kernel_stack.wrapping_sub(8)) || !writable(self.handoff) {
            return Err(Stays::Handoff);
        }
        Ok(())
    }
}
