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

//! The glyph draws, looked at for the text watch (crate::text::watch) when it
//! is built in: a raster blitted with coverage past the clip or the surface's
//! edge, and coverage that lands outside the panel a caller named. Without the
//! watch these are Target's own blit and blend, and look at nothing. Either
//! way they are kept to the rows the paint may change (paint/clip.rs), once
//! the watch has looked against the surface's own clip, so a run that
//! crosses the edge of a band is not called cut.

use super::raster::Raster;
use super::target::Target;
use crate::text::watch::{covered, dropped, WATCHING};

/// Target::blit, the raster looked at first.
pub(super) fn blit(t: &mut Target, r: &Raster, ox: i32, oy: i32, argb: u32) {
    if WATCHING {
        look(t, r, (ox, oy));
    }
    in_rows(t, |t| t.blit(r, ox, oy, argb));
}

/// Target::blend, the sample looked at first.
pub(super) fn blend(t: &mut Target, x: i32, y: i32, argb: u32, cov: u8) {
    if WATCHING && cov != 0 {
        let [x0, y0, x1, y1] = t.clip;
        let (x, y) = (i64::from(x), i64::from(y));
        match x < x0 || y < y0 || x >= x1 || y >= y1 {
            true => dropped(),
            false => covered(x, y),
        }
    }
    in_rows(t, |t| t.blend(x, y, argb, cov));
}

/* `draw` on `t` with its clip cut to the rows the paint may change, then
the clip as it was. */
fn in_rows(t: &mut Target, draw: impl FnOnce(&mut Target)) {
    let (top, bottom) = crate::paint::clip::rows();
    let clip = t.clip;
    t.clip[1] = clip[1].max(i64::from(top));
    t.clip[3] = clip[3].min(i64::from(bottom));
    draw(t);
    t.clip = clip;
}

/* Every covered sample of the raster at `o`: dropped where it falls past the
clip, else said where it lands. */
fn look(t: &Target, r: &Raster, o: (i32, i32)) {
    let [x0, y0, x1, y1] = t.clip;
    let (ox, oy) = (i64::from(o.0), i64::from(o.1));
    for ry in 0..i64::from(r.h) {
        for rx in 0..i64::from(r.w) {
            let at = (ry * i64::from(r.w) + rx) as usize;
            if r.cov.get(at).is_none_or(|&c| c == 0) {
                continue;
            }
            let (x, y) = (ox + rx, oy + ry);
            match x < x0 || y < y0 || x >= x1 || y >= y1 {
                true => dropped(),
                false => covered(x, y),
            }
        }
    }
}
