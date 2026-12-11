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

use nonos_libc::{slice::service::mmap_fresh, mk_munmap};

use crate::compositor_client;

const PROT_READ_WRITE: i32 = 0x3;
const MAP_PRIVATE_ANON: i32 = 0x22;

pub struct Overlay {
    pub width: u32,
    pub height: u32,
    pub stride: u32,
    pub byte_len: u64,
    pub backing_va: u64,
}

pub fn allocate(compositor_port: u32, request_id: u32) -> Result<Overlay, &'static str> {
    let display = super::patient::patiently(20, 50, || {
        compositor_client::query_display_info(compositor_port, request_id)
            .map_err(|_| "compositor call failed")
    })?;
    let stride = display.stride;
    let byte_len =
        (stride as u64).checked_mul(display.height as u64).ok_or("overlay size overflow")?;
    let base =
        mmap_fresh(byte_len as usize, (PROT_READ_WRITE) as u32).unwrap_or_else(|e| e as *mut u8);
    if (base as isize) <= 0 {
        return Err("overlay mmap failed");
    }
    Ok(Overlay {
        width: display.width,
        height: display.height,
        stride,
        byte_len,
        backing_va: base as u64,
    })
}

/// Give the backing back, once nothing the compositor holds points at it.
pub fn free(overlay: &Overlay) {
    let _ = mk_munmap(overlay.backing_va as *mut u8, overlay.byte_len as usize);
}
