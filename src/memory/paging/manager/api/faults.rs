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

//! `handle_page_fault`: looks up the faulting thread group for demand fills,
//! resolves the fault under `PAGING_MANAGER` with interrupts off, then
//! commits any remote TLB flush a copy-on-write owes.

use super::globals::{PAGING_MANAGER, PAGING_STATS};
use crate::arch::run_without_interrupts as without_interrupts;
use crate::memory::addr::VirtAddr;
use crate::memory::paging::constants::PF_PRESENT;
use crate::memory::paging::error::PagingResult;
use crate::smp::lock_responsive;

pub fn handle_page_fault(virtual_addr: VirtAddr, error_code: u64) -> PagingResult<()> {
    /*
     * The thread group a demand fill is charged to, looked up in the process
     * table before the paging lock is taken, so the fill never holds the
     * two together. Only a not-present fault can be a demand fill.
     */
    let group = if error_code & PF_PRESENT == 0 {
        crate::process::current_process_id().unwrap_or(0)
    } else {
        0
    };
    let flush = without_interrupts(|| {
        let mut manager = lock_responsive(&PAGING_MANAGER);
        manager.handle_page_fault(virtual_addr, error_code, group, &PAGING_STATS)
    })?;
    /*
     * After the lock: a copy-on-write resolution replaces a present entry and
     * owes a remote flush; a demand fill owes none.
     */
    flush.commit();
    Ok(())
}
