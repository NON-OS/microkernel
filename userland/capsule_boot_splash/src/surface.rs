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

use nonos_libc::{
    slice::service::mmap_fresh, slice::service::service_lookup_into, slice::surface::surface_register, mk_surface_share, SurfaceDescriptor,
    SURFACE_FORMAT_ARGB8888,
};

const PROT_READ_WRITE: i32 = 0x3;
const MAP_PRIVATE_ANON: i32 = 0x22;

pub(crate) fn setup(w: u32, h: u32, stride: u32) -> Option<(u64, u64)> {
    let byte_len = (stride as u64).checked_mul(h as u64)?;
    let base =
        mmap_fresh(byte_len as usize, (PROT_READ_WRITE) as u32).unwrap_or_else(|e| e as *mut u8);
    // A refused map answers a negative errno, never null (sys_mmap).
    if (base as isize) <= 0 {
        return None;
    }
    let base_va = base as u64;
    let desc = SurfaceDescriptor {
        width: w,
        height: h,
        stride,
        format: SURFACE_FORMAT_ARGB8888,
        byte_len,
        base_va,
        flags: 0,
        owner_pid: 0,
        writable: 0,
    };
    let sid = surface_register(&desc);
    if sid < 0 {
        return None;
    }
    let handle = mk_surface_share(sid as u64, compositor_pid(), 0);
    if handle <= 0 {
        return None;
    }
    Some((base_va, handle as u64))
}

/// The pid of the compositor, 0 when it is gone: the splash is shared with it
/// alone, read-only.
fn compositor_pid() -> u32 {
    let name = b"compositor";
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid));
    if rc < 0 {
        0
    } else {
        pid
    }
}
