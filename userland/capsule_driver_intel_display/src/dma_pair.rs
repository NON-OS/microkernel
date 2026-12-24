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

//! Two scanout surfaces of one size as DMA grants, high and write-combining
//! those of (the display pool), each contiguous from its first IOVA. Half a pair is
//! never kept: the first grant goes back when the second is refused.

use nonos_libc::{
    mk_dma_unmap, slice::into::dma_map_into, DmaMapOut, MK_DMA_MAP_HIGH, MK_DMA_MAP_WC,
};

use crate::dma_whole::{whole, E_GRANT_SHORT};
use crate::error::{IntelError, IntelResult};

#[derive(Clone, Copy, Debug)]
pub struct Pair {
    pub va: [u64; 2],
    pub iova: [u64; 2],
    pub grant: [u64; 2],
    pub len: usize,
}

/// One grant on its own, as those of the cursor image: address, IOVA, grant id.
pub fn map_one(device_id: u64, epoch: u64, len: u64) -> IntelResult<(u64, u64, u64)> {
    one(device_id, epoch, len).map(|o| (o.user_va, o.device_addr, o.grant_id))
}

fn one(device_id: u64, epoch: u64, len: u64) -> IntelResult<DmaMapOut> {
    let mut out = DmaMapOut { user_va: 0, device_addr: 0, length: 0, grant_id: 0 };
    let rc = dma_map_into(device_id, epoch, len, MK_DMA_MAP_HIGH | MK_DMA_MAP_WC, &mut out);
    if rc < 0 {
        return Err(IntelError::Broker(rc));
    }
    if !whole(out.length, out.device_addr, len) {
        let _ = mk_dma_unmap(out.grant_id);
        return Err(IntelError::Broker(E_GRANT_SHORT));
    }
    Ok(out)
}

pub fn map_pair(device_id: u64, epoch: u64, len: u64) -> IntelResult<Pair> {
    let a = one(device_id, epoch, len)?;
    let b = match one(device_id, epoch, len) {
        Ok(b) => b,
        Err(e) => {
            let _ = mk_dma_unmap(a.grant_id);
            return Err(e);
        }
    };
    Ok(Pair {
        va: [a.user_va, b.user_va],
        iova: [a.device_addr, b.device_addr],
        grant: [a.grant_id, b.grant_id],
        len: len as usize,
    })
}
