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

//! The band's plane: universal plane 2 over the primary, a small linear
//! surface of the driver's own holding the compositor's band while plane 1
//! scans a client's buffer out (SKL PRM Vol 2c, PLANE_* for plane 2,
//! PLANE_BUF_CFG and PLANE_WM per plane, 0x100 apart). Its display buffer
//! run is carved from the end of plane 1's (band_carve.rs). Its registers
//! latch with its own PLANE_SURF.

use super::access::Mmio;
use super::error::Error;
use super::gen::PlaneKind;
use super::pipe::Pipe;
use super::plane::SURF_ALIGN;
use super::plane_read::ENABLE;
use super::plane_regs as r;

pub const PLANE: u32 = 2;
/// The band image's row stride: 128 pixels, a multiple of 64 bytes.
pub const STRIDE: u32 = 512;
/// Its memory: 32 rows of 512 bytes, four GGTT entries.
pub const PAGES: u32 = 4;
pub const BYTES: usize = (STRIDE * 32) as usize;
/// The blocks the band's run takes from plane 1's (one 512-byte line
/// each, with room for the latency's lines).
pub const BLOCKS: u32 = 8;

pub use super::band_carve::{carve, carve_regs, still_carved, trim};

/// Show the band image at graphics address `surf`, `size` pixels at `at`
/// on the pipe, opaque, over plane 1.
pub fn show(
    m: &mut dyn Mmio,
    kind: PlaneKind,
    p: Pipe,
    surf: u32,
    at: (u32, u32),
    size: (u32, u32),
) -> Result<(), Error> {
    let (w, h) = size;
    let fits = (1..=STRIDE / 4).contains(&w) && (1..=32).contains(&h);
    if kind == PlaneKind::Primary || !surf.is_multiple_of(SURF_ALIGN) || !fits {
        return Err(Error::Argument);
    }
    m.write(r::plane_stride(p, PLANE), kind.stride_reg(STRIDE));
    m.write(r::plane_offset(p, PLANE), 0);
    m.write(r::plane_pos(p, PLANE), (at.1 << 16) | at.0);
    m.write(r::plane_size(p, PLANE), ((h - 1) << 16) | (w - 1));
    m.write(r::plane_ctl(p, PLANE), ENABLE | kind.format_argb());
    m.write(r::plane_surf(p, PLANE), surf);
    Ok(())
}

/// Turn plane 2 off and give its run back to nobody: from its next latch
/// it fetches nothing.
pub fn hide(m: &mut dyn Mmio, p: Pipe) {
    let surf = m.read(r::plane_surf(p, PLANE));
    m.write(r::plane_ctl(p, PLANE), 0);
    m.write(r::plane_surf(p, PLANE), surf);
}
