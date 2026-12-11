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

//! A process created as an admitted copy (capsule_spawn::admitted_copies),
//! marked so before it enters the table. The mark, not the `copy.` label,
//! is what the live-copy count reads, and only a copy carries the label
//! (table/create.rs), so no other process can stand in for a copy.

use core::sync::atomic::Ordering;

use super::pcb::ProcessControlBlock;

/// A PCB flag bit: 63 is CONTINUED, 62 the released tables, 61 the system
/// tier, 60 installing.
pub(crate) const COPY: u64 = 1 << 59;

pub(crate) fn is_copy(pcb: &ProcessControlBlock) -> bool {
    pcb.flags.load(Ordering::Acquire) & COPY != 0
}

/// Refuses `name` unless it carries the `copy.` label exactly when `flags`
/// mark a copy (admitted_copies::label_admitted).
pub(crate) fn label_admitted(name: &str, flags: u64) -> Result<(), &'static str> {
    use crate::kernel_core::process_spawn::capsule_spawn::admitted_copies as copies;
    if copies::label_admitted(name, flags & COPY != 0) {
        Ok(())
    } else {
        Err("the copy. label names an admitted copy, and a copy carries it")
    }
}
