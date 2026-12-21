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

use alloc::vec::Vec;

use nonos_toolkit::paint::resample::source_span;

use crate::state::ctx::logo_kept::{LogoKept, Scaled, SIZES};
use crate::state::Context;

use super::super::blit::blit_means;
use super::super::blit_mean::area_mean;

// Real brand mark, from the shared icon source at 512x556 RGBA and
// alpha-blitted so the dock icon stays crisp at any size. `color` is ignored:
// the asset already carries the brand teal.
const ICON: &[u8] = include_bytes!("../../../../assets/icons/nonos_logo.rgba");
const ICON_W: u32 = 512;
const ICON_H: u32 = 556;
// The asset holds every pixel its size names, so the means read inside it.
const _: () = assert!(ICON.len() == (ICON_W * ICON_H * 4) as usize);

pub fn paint(ctx: &Context, x: u32, y: u32, size: u32, _color: u32) {
    if size == 0 {
        return;
    }
    let dh = size;
    let dw = (size * ICON_W / ICON_H).max(1);
    let dx = x + size.saturating_sub(dw) / 2;
    let surface = (ctx.backing_va, ctx.stride, ctx.width, ctx.height);
    let mut logo = ctx.logo.borrow_mut();
    blit_means(surface, (dx, y), kept(&mut logo, (dw, dh)));
}

/// The logo at `dw` by `dh`, scaled once and kept: each pixel the area mean
/// of the source under it, as a scaled blit takes it.
fn kept(logo: &mut LogoKept, (dw, dh): (u32, u32)) -> &Scaled {
    if let Some(i) = logo.kept.iter().position(|(size, _)| *size == (dw, dh)) {
        return &logo.kept[i];
    }
    if logo.kept.len() >= SIZES {
        logo.kept.remove(0);
    }
    let mut means = Vec::with_capacity((dw * dh) as usize);
    for row in 0..dh {
        let ys = source_span(row, ICON_H, dh);
        for col in 0..dw {
            let mean = area_mean(ICON, ICON_W, ICON_H, source_span(col, ICON_W, dw), ys);
            means.push(mean.map(|(r, g, b, a)| [r as u8, g as u8, b as u8, a as u8]));
        }
    }
    logo.kept.push(((dw, dh), means));
    &logo.kept[logo.kept.len() - 1]
}
