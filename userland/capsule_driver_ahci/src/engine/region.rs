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

//! A region of memory mapped for the HBA, with its physical address.

use nonos_libc::{mk_dma_unmap, slice::into::dma_map_into, DmaMapOut, MK_DMA_MAP_DMA32};

use crate::constants::regs::CAP_S64A;

use crate::error::{AhciError, AhciResult};

/// The page a grant must start on, as the NVMe driver holds its grants.
const PAGE_MASK: u64 = 0xfff;
/// A grant shorter than asked or off its page, given back unused: EFAULT,
/// so the port's line reads as memory not given (setup/port_refused.rs).
pub const E_GRANT_SHORT: i64 = -14;

pub struct DmaRegion {
    grant_id: u64,
    user_va: u64,
    device_addr: u64,
    len: u64,
}

impl DmaRegion {
    /// Map `length` bytes for the HBA. `flags` is `MK_DMA_MAP_DMA32` for an
    /// HBA without CAP.S64A (`dma_flags`), which names memory with 32 bits.
    pub fn map(device_id: u64, claim_epoch: u64, length: u64, flags: u32) -> AhciResult<Self> {
        let mut out = DmaMapOut { user_va: 0, device_addr: 0, length: 0, grant_id: 0 };
        let r = dma_map_into(device_id, claim_epoch, length, flags, &mut out);
        if r < 0 {
            return Err(AhciError::BrokerCallFailed(r));
        }
        let (grant_id, user_va, device_addr) = (out.grant_id, out.user_va, out.device_addr);
        // As the NVMe driver holds its grants: one short of the length asked,
        // or off its page, goes back now, before any address of it reaches a
        // port.
        if out.length < length || (user_va | device_addr) & PAGE_MASK != 0 {
            let _ = mk_dma_unmap(grant_id);
            return Err(AhciError::BrokerCallFailed(E_GRANT_SHORT));
        }
        Ok(Self { grant_id, user_va, device_addr, len: length })
    }

    pub const fn user_va(&self) -> u64 {
        self.user_va
    }

    pub const fn device_addr(&self) -> u64 {
        self.device_addr
    }

    /// Bytes mapped from `user_va`.
    pub const fn len(&self) -> u64 {
        self.len
    }
}

impl Drop for DmaRegion {
    fn drop(&mut self) {
        let _ = mk_dma_unmap(self.grant_id);
    }
}

/// The DMA map flags for an HBA whose CAP reads `cap`. Without S64A the
/// upper address registers (PxCLBU, PxFBU, CTBAU, DBAU) are read-only zero,
/// so a buffer above 4 GiB would be reached at its address modulo 4 GiB.
pub const fn dma_flags(cap: u32) -> u32 {
    if cap & CAP_S64A == 0 {
        MK_DMA_MAP_DMA32
    } else {
        0
    }
}
