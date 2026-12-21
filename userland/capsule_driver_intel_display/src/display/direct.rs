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

//! SCANOUT on a taken-over output (Gen9 on, universal planes): the band
//! is copied from the primary into the driver's band image and shown on
//! plane 2; the client's buffer, lent to the device read only through its
//! IOMMU domain, is mapped at one of two GGTT slots and plane 1 flips to
//! it at the vertical blank. The buffer shown before is unmapped and given
//! back only once plane 1 shows the new one. A FLUSH of the primary flips
//! plane 1 back to the driver's own surface and lets go of the client's
//! buffer and the band plane only after that flip (`leave`). Every refusal
//! leaves what was shown on screen.

use nonos_gfx_serve::Shadow;
use nonos_gfx_wire::Rect;

use super::frames::{Frames, Lent};
use super::head::Head;
use crate::engine::access::Mmio;
use crate::engine::band_plane::{self, BYTES, STRIDE};
use crate::engine::ggtt;
use crate::engine::plane_regs as r;

/// GGTT entries a plane surface is aligned to (256 KiB).
const ALIGN: u32 = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    pub lent: Lent,
    /// The GGTT slot (0 or 1) it is mapped at, and its entries.
    pub slot: usize,
    pub pages: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Direct {
    /// The client buffer plane 1 scans out now.
    pub shown: Option<Shown>,
    /// The band image's graphics address once mapped.
    pub band: Option<u32>,
    /// Plane 2's display buffer run was carved from plane 1's.
    pub carved: bool,
}

/// Where in the output's window the band image and the two client slots
/// of `pages` entries go: above the cursor's entries, each aligned, below
/// the lowest of the driver's own surfaces. None when they do not fit.
pub fn layout(window: (u32, u32), lowest_surface: u32, pages: u32) -> Option<(u32, [u32; 2])> {
    let band = (window.0 + 4).next_multiple_of(ALIGN);
    let span = pages.next_multiple_of(ALIGN);
    let first = band.checked_add(ALIGN)?;
    let end = first.checked_add(span.checked_mul(2)?)?;
    (end <= lowest_surface && end <= window.1).then_some((band, [first, first + span]))
}

/// The band's rows of `shadow` into the band image; its first IOVA.
pub(super) fn band_image<F: Frames>(frames: &mut F, shadow: &Shadow, b: Rect) -> Option<u64> {
    let row = b.width as usize * 4;
    let mut iova = None;
    for y in 0..b.height as usize {
        let from = (b.y as usize + y) * shadow.stride as usize + b.x as usize * 4;
        let src = shadow.bytes.get(from..from.checked_add(row)?)?;
        if row > STRIDE as usize || (y + 1) * STRIDE as usize > BYTES {
            return None;
        }
        iova = Some(frames.band_row(y, src)?);
    }
    iova
}

/// Plane 1 shows the driver's own surface again (its stride set back
/// before the flip, `own_stride`): hide the band plane and give the client
/// buffer back.
pub fn leave<F: Frames>(m: &mut dyn Mmio, h: &mut Head<F>) {
    let Some(sh) = h.direct.shown.take() else { return };
    band_plane::hide(m, h.scan.pipe);
    let lowest = h.scan.surfaces[0].min(h.scan.surfaces[1]) / 4096;
    match layout(h.window, lowest, sh.pages) {
        Some((_, slots)) => unlend(m, h, slots[sh.slot], sh.pages, sh.lent),
        None => h.frames.give_back(sh.lent),
    }
}

/// Before a flip back to the driver's own surface: plane 1's stride as
/// that surface's, armed by the flip's PLANE_SURF.
pub fn own_stride<F: Frames>(m: &mut dyn Mmio, h: &Head<F>) {
    if h.direct.shown.is_some() {
        let kind = h.scan.firmware.kind;
        m.write(r::plane_stride(h.scan.pipe, 1), kind.stride_reg(h.scan.stride));
    }
}

pub(super) fn unlend<F: Frames>(
    m: &mut dyn Mmio,
    h: &mut Head<F>,
    first: u32,
    pages: u32,
    lent: Lent,
) {
    let _ = ggtt::unmap(m, h.out.ggtt, first, pages, h.window.1);
    h.frames.give_back(lent);
}
