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

//! The loader where the firmware put it. A machine with much memory may place
//! the image and the stack past the low window, and the loader runs on there
//! for the last steps after the CR3 write.

use uefi::table::boot::BootServices;

use super::constants::{PTE_NX, PTE_RW};
use super::fb_window::past_window;
use super::leaving::STACK_ROOM;
use super::mapper::map_4k_run;
use super::table::PageTable;

/// The image of the loader, base and size, and its stack pointer.
#[derive(Clone, Copy)]
pub struct Own {
    pub image: (u64, u64),
    pub stack: u64,
}

/// Map what lies past the window at its own address. Nothing here runs yet:
/// hold_wx lets the image.
pub fn map_own(bs: &BootServices, pml4: PageTable, own: Own) -> Result<(), &'static str> {
    let stack = (own.stack.saturating_sub(STACK_ROOM), 2 * STACK_ROOM);
    for (base, len) in [own.image, stack] {
        if let Some((start, size)) = past_window(base, len) {
            map_4k_run(bs, pml4, start, start, size, PTE_RW | PTE_NX)?;
        }
    }
    Ok(())
}
