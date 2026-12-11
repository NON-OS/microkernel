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
//! The read surface: SURFACE bytes of the memory of the capsule, page
//! aligned, registered as a surface the capsule holds attached, so the
//! kernel can lend it to the drive for a direct read. It lives as long as
//! the capsule, and nothing else is ever registered in its name.

use super::blocks::SURFACE;
use alloc::alloc::{alloc_zeroed, Layout};
use nonos_libc::{
    mk_getpid, mk_surface_share, slice::surface::surface_register, SurfaceDescriptor,
    SURFACE_FORMAT_ARGB8888,
};

const PAGE: usize = 4096;
/// The surface as the registry sees it: rows of one page, ARGB pixels.
const ROW: u32 = PAGE as u32;

pub struct Surface {
    pub handle: u64,
    /// SURFACE bytes the drive writes between views: never borrowed across
    /// a read, so no reference sees them change.
    at: *const u8,
}

impl Surface {
    /// The surface, or the errno of the kernel for a register it refused; a heap
    /// with no room for it is ENOMEM.
    pub fn new() -> Result<Surface, i64> {
        let layout = Layout::from_size_align(SURFACE as usize, PAGE).map_err(|_| -22)?;
        // SAFETY: the layout is SURFACE bytes, not zero; a null answer is
        // checked before the pointer is used.
        let at = unsafe { alloc_zeroed(layout) };
        if at.is_null() {
            return Err(-12);
        }
        let desc = SurfaceDescriptor {
            width: ROW / 4,
            height: (SURFACE / u64::from(ROW)) as u32,
            stride: ROW,
            format: SURFACE_FORMAT_ARGB8888,
            byte_len: SURFACE,
            base_va: at as u64,
            ..SurfaceDescriptor::default()
        };
        // The register answers the id of the surface; the attach the kernel lends
        // is the handle of the owner, which a share to its own process gives.
        let sid = surface_register(&desc);
        if sid < 0 {
            return Err(sid);
        }
        match mk_surface_share(sid as u64, mk_getpid(), 0) {
            h if h >= 0 => Ok(Surface { handle: h as u64, at }),
            e => Err(e),
        }
    }

    /// The first `n` bytes of the surface as the last read left them. Taken by
    /// `&mut self`, so it ends before the next read is asked for.
    pub fn view(&mut self, n: usize) -> &[u8] {
        // SAFETY: `at` is SURFACE bytes the allocator gave and nothing frees;
        // `n` is clamped to them; the drive writes them only during a read,
        // which needs this surface mutably and so cannot overlap the view.
        unsafe { core::slice::from_raw_parts(self.at, n.min(SURFACE as usize)) }
    }
}
