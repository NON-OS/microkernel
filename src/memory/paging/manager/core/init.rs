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

//! `PagingManager::init`: adopts the root the boot path left installed as
//! the active page table, logs it, and registers the kernel address space.

use super::types::PagingManager;
use crate::arch::paging::read_root;
use crate::memory::addr::PhysAddr;
use crate::memory::paging::error::PagingResult;

impl PagingManager {
    pub fn init(&mut self) -> PagingResult<()> {
        if self.initialized {
            return Ok(());
        }
        // Adopt whatever table the boot path left installed. read_root
        // already masks the ASID or PCID off the register and returns the
        // the physical base of the table. It is not an entry: on riscv64 an entry
        // address sits at bit 10, so descriptor::address would misread it.
        let root = read_root();
        // Under the switch the loader's tables are copied into the table
        // pool first and the copy runs from here on (table_takeover.rs).
        #[cfg(all(feature = "nonos-ro-page-tables", target_arch = "x86_64"))]
        // SAFETY: paging init runs once, on the boot CPU before any other
        // starts, interrupts off (api/init.rs); `root` is the running root.
        let root = unsafe { crate::memory::paging::table_takeover::adopt(root) }
            .ok_or(crate::memory::paging::error::PagingError::FrameAllocationFailed)?;
        self.active_page_table = Some(PhysAddr::new(root));
        let mut l = crate::sys::serial::Line::new();
        l.str(b"[VM] adopted root ").hex(root).end();
        self.initialized = true;
        self.create_kernel_address_space()?;
        Ok(())
    }
}
