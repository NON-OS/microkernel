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

//! A damaged rectangle composed on several threads, as the compositor would
//! on a machine of several cores: each band's covers found on one thread
//! (frame_pacer/compose.rs band_covers, which may read a layer for
//! opacity), then the bands painted (paint_band, which reads the layers and
//! writes only its own rows) on `threads` threads, which all join before the
//! pointer is drawn and the call returns, so nothing could be shown half painted. No lock is taken:
//! the threads share only what they read.

use crate::attach::MAX_ATTACH;
use crate::damage::Rect;
use crate::frame_pacer::compose::{band_covers, paint_band, Covers, ROW, TILE};
use crate::scene::Layer;
use crate::sw_blitter::Surface;
use crate::visible::visible_layers;

use super::desk::Desk;

/// The bands of `rect` as compose takes them: at most `ROW` squares across
/// and one square high.
pub fn bands(rect: Rect) -> Vec<Rect> {
    let (x1, y1) = (rect.x + rect.width, rect.y + rect.height);
    let part = TILE * ROW as u32;
    let mut out = Vec::new();
    let mut y = rect.y;
    while y < y1 {
        let h = TILE.min(y1 - y);
        let mut x = rect.x;
        while x < x1 {
            let w = part.min(x1 - x);
            out.push(Rect { x, y, width: w, height: h });
            x += w;
        }
        y += h;
    }
    out
}

/// `rect` of the desk's canvas composed with its bands painted on
/// `threads` threads.
pub fn compose_on(d: &mut Desk, rect: Rect, threads: usize) {
    let dst = Surface {
        base_va: d.canvas.as_mut_ptr() as u64,
        stride: d.width * 4,
        width: d.width,
        height: d.height,
        byte_len: d.canvas.len() as u64 * 4,
    };
    let mut layers = [(Layer::default(), Surface::default(), None); MAX_ATTACH];
    let n = visible_layers(&mut d.scene, &mut d.attach, &mut d.kernel, &mut d.damage, &mut layers);
    let drawn = &mut layers[..n];
    let all = |_: &Layer| true;
    let bands = bands(rect);
    let covers: Vec<Covers> =
        bands.iter().map(|b| band_covers(*b, drawn, &mut d.scene, &all)).collect();
    let drawn = &*drawn;
    let per = bands.len().div_ceil(threads.max(1)).max(1);
    std::thread::scope(|s| {
        for (bs, cs) in bands.chunks(per).zip(covers.chunks(per)) {
            s.spawn(move || {
                for (b, c) in bs.iter().zip(cs) {
                    paint_band(dst, *b, drawn, c, &all);
                }
            });
        }
    });
    // The pointer last, over every band, as compose draws it.
    if let Some((x, y)) = d.cursor {
        let code = crate::state::cursor_pick::shape_at(drawn.iter().map(|(l, _, _)| l), x, y);
        let size = (dst.width, dst.height);
        crate::frame_pacer::cursor::blit_shape(dst.base_va, dst.stride, size, (x, y), code, rect);
    }
}
