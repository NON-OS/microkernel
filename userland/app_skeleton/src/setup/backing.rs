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

use nonos_libc::slice::service::mmap_fresh;

const PROT_READ_WRITE: i32 = 0x3;
const MAP_PRIVATE_ANON: i32 = 0x22;

pub(super) fn alloc_backing(width: u32, height: u32) -> Result<(u64, u32, u64), &'static str> {
    if width == 0 || height == 0 {
        return Err("zero rect");
    }
    let stride = width.checked_mul(4).ok_or("stride overflow")?;
    let byte_len = (stride as u64).checked_mul(height as u64).ok_or("backing size overflow")?;
    let base =
        mmap_fresh(byte_len as usize, (PROT_READ_WRITE) as u32).unwrap_or_else(|e| e as *mut u8);
    if (base as isize) <= 0 {
        return Err("backing mmap failed");
    }
    let words = usize::try_from(byte_len / 4).map_err(|_| "backing size overflow")?;
    // SAFETY: `base` is a fresh private anonymous mapping of `byte_len`
    // writable bytes, checked above, and `words` is `byte_len / 4`.
    let pixels = unsafe { core::slice::from_raw_parts_mut(base as *mut u32, words) };
    pixels.fill(0);
    Ok((base as u64, stride, byte_len))
}
