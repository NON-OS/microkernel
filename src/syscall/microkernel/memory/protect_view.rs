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

//! Each page of a MkMprotect range as it stands, read under the lock of the
//! address space (space_lock.rs), for the rules of protect_rule.rs, and the
//! frame each was judged on, which the change then asks for again
//! (reprotect_span_in_asid), so a page whose frame changed is not changed.

use crate::kernel_core::surface_registry::pin::held_frames::held_among;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::manager::api::{page_in_asid, relro_in_asid, translate_in_asid};
use crate::memory::paging::PagePermissions;

use super::consts::PAGE_SIZE;
use super::protect_leaves::{Room, EXEC, FRAME, HELD, PRESENT};
use super::protect_rule::PageNow;

/// The pages of one chunk as read last, with what they are judged against,
/// in memory taken once for the whole call.
pub(super) struct View {
    start: u64,
    /// One word per page read (protect_leaves.rs), up to the first page
    /// absent or held, and the frames among them a surface holds.
    room: Room,
    relro: Option<(u64, u64)>,
}

impl View {
    /// A view with room for reads of up to `pages` pages. None when there
    /// is no memory for it.
    pub(super) fn new(pages: u64) -> Option<Self> {
        Some(Self { start: 0, room: Room::new(pages)?, relro: None })
    }

    /// Read the pages up to the first absent or held, `between(i)` before
    /// page `i`, then mark the frames a surface holds among them, under
    /// the pin gate. Takes no memory.
    pub(super) fn read(&mut self, asid: u32, start: u64, pages: u64, between: impl Fn(usize)) {
        let device =
            crate::hardware::broker::touches_device_window(start, pages * PAGE_SIZE as u64);
        self.room.read(pages, |i| {
            between(i);
            let va = VirtAddr::new(start + (i * PAGE_SIZE) as u64);
            match page_in_asid(asid, va) {
                Some((frame, perms)) => {
                    let frame = frame.as_u64() & FRAME;
                    let exec = if perms.contains(PagePermissions::EXECUTE) { EXEC } else { 0 };
                    let held = (device
                        && crate::hardware::broker::touches_device_window(
                            va.as_u64(),
                            PAGE_SIZE as u64,
                        ))
                        || crate::sys::clock::page::is_frame(frame);
                    frame | PRESENT | exec | if held { HELD } else { 0 }
                }
                None if translate_in_asid(asid, va).is_some() => HELD,
                None => 0,
            }
        });
        held_among(|frame| self.room.mark(frame));
        (self.start, self.relro) = (start, relro_in_asid(asid));
    }

    /// Page `i`; None when nothing maps it, or when it lies past the page
    /// the read stopped at, which is never judged. A page inside a larger
    /// block is held: no native mapping is made of one, and a block is not
    /// a page that can change alone.
    pub(super) fn page(&self, i: usize) -> Option<PageNow> {
        let va = self.start + (i * PAGE_SIZE) as u64;
        let relro = self.relro.is_some_and(|(lo, hi)| va >= lo && va < hi);
        let leaf = self.room.leaves().get(i).copied().unwrap_or(0);
        if leaf & HELD != 0 {
            return Some(PageNow { exec: leaf & EXEC != 0, held: true, relro });
        }
        if leaf & PRESENT == 0 {
            return None;
        }
        let held = self.room.held(leaf & FRAME);
        Some(PageNow { exec: leaf & EXEC != 0, held, relro })
    }

    /// The frame page `i` was judged on.
    pub(super) fn frame(&self, i: usize) -> PhysAddr {
        PhysAddr::new(self.room.leaves().get(i).map_or(0, |l| l & FRAME))
    }
}
