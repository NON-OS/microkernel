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

//! A DMA region taken from the pool, in whole pages.

use super::page::{MAX_PAGES_PER_GRANT, PAGE_SIZE};
use super::pool::DmaPool;
use super::region::DmaRegion;
use crate::error::{XhciError, XhciResult};
use nonos_libc::{slice::into::dma_map_into, DmaMapOut};

/// A grant given back unused because it was short or off its page:
/// EFAULT, read as refused.
pub const E_GRANT_SHORT: i64 = -14;
impl DmaPool {
    pub fn alloc(&self, requested: u64) -> XhciResult<DmaRegion> {
        if requested == 0 {
            return Err(XhciError::ControllerUnsupported);
        }
        let length = (requested + PAGE_SIZE - 1) & !(PAGE_SIZE - 1);
        if length / PAGE_SIZE > MAX_PAGES_PER_GRANT {
            return Err(XhciError::ControllerUnsupported);
        }
        let mut out = DmaMapOut { user_va: 0, device_addr: 0, length: 0, grant_id: 0 };
        let r = dma_map_into(self.device_id, self.claim_epoch, length, 0, &mut out);
        if r < 0 {
            return Err(XhciError::BrokerCallFailed(r));
        }
        let region = DmaRegion {
            user_va: out.user_va,
            device_addr: out.device_addr,
            length: out.length,
            grant_id: out.grant_id,
        };
        // As the NVMe driver holds its grants: one shorter than the pages
        // asked, or that does not start on a bus page, goes back now.
        if region.length < length || region.device_addr & (PAGE_SIZE - 1) != 0 {
            return Err(XhciError::BrokerCallFailed(E_GRANT_SHORT));
        }
        if !self.addr64 && !below_4g(region.device_addr, region.length) {
            // Dropping the region unmaps the grant.
            return Err(XhciError::ControllerUnsupported);
        }
        Ok(region)
    }
}

/// Whether every byte of `[addr, addr + len)` has a 32-bit bus address.
pub fn below_4g(addr: u64, len: u64) -> bool {
    addr.checked_add(len).is_some_and(|end| end <= 1 << 32)
}
