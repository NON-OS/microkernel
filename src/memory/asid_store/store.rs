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

//! `store_in_asid`: writes bytes into another address space page by page,
//! each a present 4 KiB USER and WRITE leaf, under the paging manager lock
//! so teardown cannot free a frame mid-write.

use super::error::StoreError;
use super::pieces::piece;
use super::window::window;
use crate::memory::addr::VirtAddr;
use crate::memory::paging::manager::with_page_in_asid;
use crate::memory::paging::types::PagePermissions;

/// Write `bytes` at `va` as the address space `asid` sees it.
///
/// Each 4 KiB page of the span is translated on its own and must be a
/// present 4 KiB leaf granting USER and WRITE; the bytes for it are written
/// into the frame of that page and no further. A 2 MiB or 1 GiB block is no 4 KiB
/// leaf (leaf_in_asid returns None for one), so a block mapping is refused
/// rather than written through: the frame-bound below holds only for a
/// 4 KiB frame. A page that fails refuses the rest of the store, and the
/// pages before it stay written; a span inside one page is therefore written
/// whole or not at all.
///
/// Each page is walked and written under the paging manager lock
/// (`with_page_in_asid`). The target is a process the loader is still
/// building, but its pid is in the process table from creation on, and a
/// kill by its parent or a ProcessControl holder tears it down
/// (syscall/microkernel/kill.rs, process/exit/teardown.rs). The teardown
/// takes the space out of the manager under that lock and only then frees
/// its frames (paging/manager/api/address_space.rs:40-46), so a page found
/// under the lock is written before its frame can be freed, and a page of a
/// space already taken is not found. Writing after the lock is dropped, as
/// the relocation pass once did, could land in a frame already freed and
/// handed to someone else.
pub fn store_in_asid(asid: u32, va: u64, bytes: &[u8]) -> Result<(), StoreError> {
    va.checked_add(bytes.len() as u64).ok_or(StoreError::Overflow)?;
    // USER keeps the kernel half out: no kernel mapping carries it, so a span
    // that reaches the kernel half is refused at its first such page. WRITE
    // keeps a read-only page read-only.
    let need = PagePermissions::USER | PagePermissions::WRITE;
    let mut done = 0usize;
    while let Some(p) = piece(va, done, bytes.len()) {
        with_page_in_asid(asid, VirtAddr::new(p.page), |page| {
            let (frame, perms) = page.ok_or(StoreError::Unmapped)?;
            if !perms.contains(need) {
                return Err(StoreError::NotWritable);
            }
            let dst = window(frame, p.offset, p.len)?;
            /*
             * SAFETY: `window` bounded `dst` to `p.len` bytes of the one
             * frame the address space maps at `p.page`, which the held lock
             * keeps from being freed, and `piece` bounded `p.len` by the
             * bytes left in `bytes`. A kernel slice and a directmap frame do
             * not overlap.
             */
            unsafe { core::ptr::copy_nonoverlapping(bytes[p.done..].as_ptr(), dst, p.len) };
            Ok(())
        })?;
        done += p.len;
    }
    Ok(())
}
