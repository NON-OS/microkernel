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

use crate::render::surface::surface;
use crate::state::Context;
use nonos_toolkit::icons::IconId;

/// What a badge shows: one of the shared icons, drawn from its mask worked
/// out once for each size (the toolkit's kept set, icons/scaled.rs), or,
/// for the dock's installed tools, a mask of their own, worked out each time
/// it is drawn.
#[derive(Clone, Copy)]
pub enum Mark {
    Id(IconId),
    #[cfg(feature = "desktop-dock")]
    Bytes(&'static [u8]),
}

// A real, anti-aliased line-icon (rasterized from SVG) tinted in the app's
// accent, over a translucent rounded tile. One cohesive icon language.
pub fn badge(ctx: &Context, x: u32, y: u32, size: u32, icon: Mark, accent: u32) {
    tiled(ctx, x, y, size, icon, accent, ctx.palette.tile_fill);
}

/* The same over a fill of the caller's choosing: an app turned off sits on grey. */
pub fn tiled(ctx: &Context, x: u32, y: u32, size: u32, icon: Mark, accent: u32, fill: u32) {
    {
        let mut buf = surface(ctx);
        let r = (size * 10 / 46).max(2);
        buf.panel(x, y, size, size, r, fill, ctx.palette.line_soft);
    }
    glyph(ctx, x, y, size, icon, accent);
}

// The same tinted glyph with no tile behind it, for surfaces that supply their
// own backing (the dock cell) or want none at all (desktop icons).
pub fn glyph(ctx: &Context, x: u32, y: u32, size: u32, icon: Mark, accent: u32) {
    let g = size * GLYPH_PCT / 100;
    art(ctx, x + size.saturating_sub(g) / 2, y + size.saturating_sub(g) / 2, g, icon, accent);
}

// The art alone, at exactly the size asked for, for callers that already own the
// spacing around it.
pub fn art(ctx: &Context, x: u32, y: u32, size: u32, icon: Mark, accent: u32) {
    let mut buf = surface(ctx);
    match icon {
        Mark::Id(id) => nonos_toolkit::icons::draw(&mut buf, id, x, y, size, accent),
        #[cfg(feature = "desktop-dock")]
        Mark::Bytes(m) => nonos_toolkit::icons::draw_mask(&mut buf, m, x, y, size, accent),
    }
}

const GLYPH_PCT: u32 = 46;
