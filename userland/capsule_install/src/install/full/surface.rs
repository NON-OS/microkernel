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

/*
 * The whole display as one overlay surface, as setup draws: a screen-sized
 * buffer shared with the compositor, and one beside it each frame is drawn
 * in, so only the rows a frame changed are copied and committed.
 */

use nonos_app_skeleton::clients::compositor::{display_info, scene_submit};
use nonos_brand::screen::commits::Commits;
use nonos_libc::{
    mk_surface_release, mk_surface_share, slice::service::mmap_fresh,
    slice::surface::surface_register,
};
use nonos_libc::{SurfaceDescriptor, SURFACE_FORMAT_ARGB8888};

const OVERLAY_Z: u32 = 1;
const PROT_READ_WRITE: i32 = 0x3;

pub(super) struct Surface {
    pub compositor: u32,
    pub router: u32,
    pub(super) base: u64,
    /// Where a frame is drawn, or 0 for the shared buffer itself.
    pub(super) back: u64,
    /// The picture behind the screens, and whether it is still to be read.
    pub art: Option<&'static [u32]>,
    pub art_due: bool,
    /// Whether the compositor heard of every row shown.
    pub commits: Commits,
    pub width: u32,
    pub height: u32,
}

pub(super) fn open() -> Result<Surface, &'static str> {
    let (compositor, router, compositor_pid) = super::peers::wait()?;
    let di = display_info(compositor, 1)?;
    let (width, height) = (di.width, di.height);
    let stride = width.checked_mul(4).ok_or("stride overflow")?;
    let byte_len = (stride as u64).checked_mul(height as u64).ok_or("size overflow")?;
    let base =
        mmap_fresh(byte_len as usize, (PROT_READ_WRITE) as u32).unwrap_or_else(|e| e as *mut u8);
    if (base as isize) <= 0 {
        return Err("backing mmap failed");
    }
    let back =
        mmap_fresh(byte_len as usize, PROT_READ_WRITE as u32).unwrap_or(core::ptr::null_mut());
    let back = if (back as isize) <= 0 { 0 } else { back as u64 };
    let format = SURFACE_FORMAT_ARGB8888;
    let base_va = base as u64;
    let desc = SurfaceDescriptor {
        width,
        height,
        stride,
        format,
        byte_len,
        base_va,
        ..Default::default()
    };
    let sid = surface_register(&desc);
    let handle = if sid < 0 { -1 } else { mk_surface_share(sid as u64, compositor_pid, 0) };
    if handle <= 0 {
        return Err("surface refused");
    }
    if let Err(why) = scene_submit(compositor, 2, handle as u64, 0, 0, width, height, OVERLAY_Z) {
        let _ = mk_surface_release(handle as u64);
        return Err(why);
    }
    let (art, art_due, commits) = (None, true, Commits::default());
    Ok(Surface { compositor, router, base: base_va, back, art, art_due, commits, width, height })
}
