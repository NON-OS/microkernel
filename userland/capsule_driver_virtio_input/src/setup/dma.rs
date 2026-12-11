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

//! The one DMA grant: the event queue ring and its buffers, coherent, as
//! the device reads the rings and writes the buffers while it runs. A grant
//! shorter than asked is given back and refused: the ring would run past it.

use nonos_libc::{slice::into::dma_map_into, mk_dma_unmap, DmaMapOut, MK_DMA_MAP_COHERENT};

use crate::constants::queue::RING_BYTES;

pub fn map(device_id: u64, epoch: u64) -> Result<DmaMapOut, &'static str> {
    let mut out = DmaMapOut { user_va: 0, device_addr: 0, length: 0, grant_id: 0 };
    let length = RING_BYTES as u64;
    if dma_map_into(device_id, epoch, length, MK_DMA_MAP_COHERENT, &mut out) < 0 {
        return Err("dma map failed (event queue)");
    }
    if out.length < length {
        let _ = mk_dma_unmap(out.grant_id);
        return Err("dma grant short (event queue)");
    }
    Ok(out)
}
