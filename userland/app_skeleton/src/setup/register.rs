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

use crate::discover::lookup_service;
use crate::log_line::{refused, say};
use nonos_libc::{
    mk_surface_share, slice::surface::surface_register, SurfaceDescriptor, SURFACE_FORMAT_ARGB8888,
};

pub(super) fn register_and_share(
    title: &[u8],
    backing_va: u64,
    width: u32,
    height: u32,
    stride: u32,
    byte_len: u64,
) -> Result<(u64, u64), &'static str> {
    let desc = SurfaceDescriptor {
        width,
        height,
        stride,
        format: SURFACE_FORMAT_ARGB8888,
        byte_len,
        base_va: backing_va,
        flags: 0,
        owner_pid: 0,
        writable: 0,
    };
    let sid = surface_register(&desc);
    if sid < 0 {
        let _ = say(&refused(title, b"surface register", sid));
        return Err("surface register rejected");
    }
    // Only the compositor maps it, read-only.
    let compositor = lookup_service(b"compositor").ok_or("compositor not announced")?;
    let handle = mk_surface_share(sid as u64, compositor.pid, 0);
    if handle <= 0 {
        let _ = say(&refused(title, b"surface share", handle));
        return Err("surface share rejected");
    }
    Ok((sid as u64, handle as u64))
}
