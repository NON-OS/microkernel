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

//! One damaged rectangle composed onto the canvas. Holds no context, so the
//! host proofs compose real pixels with it exactly as a frame does.

use crate::state::attach::{AttachCache, SurfaceKernel, MAX_ATTACH};
use crate::state::curtain_rule;
use crate::state::damage::{DamageAccumulator, Rect};
use crate::state::scene::{Layer, SceneTable};
use crate::state::visible::{visible_layers, Drawn};
use crate::sw_blitter::{self, Surface};

pub const BACKGROUND_ARGB: u32 = 0xFF10_1620;

/// The scene and the memory it is drawn from.
pub struct Scene<'a, K: SurfaceKernel> {
    pub scene: &'a mut SceneTable,
    pub attach: &'a mut AttachCache,
    pub kernel: &'a mut K,
    pub damage: &'a mut DamageAccumulator,
    /// Layers at or above this z are left out: the trusted band when a
    /// screenshot is composed, nothing (u32::MAX) for the screen.
    pub ceiling: u32,
    /// The wallpaper service's pid, whose picture alone is drawn under the
    /// lock screen (state/curtain_rule.rs); not read while none is up.
    pub wallpaper: Option<u32>,
}

/// Whether `l` has a part in this frame: under the ceiling, and while a
/// curtain is `up` only what may show with it.
fn taken(l: &Layer, ceiling: u32, up: bool, wallpaper: Option<u32>) -> bool {
    l.z < ceiling && (!up || curtain_rule::shows(l, wallpaper))
}

/// The side of the squares a damaged rectangle is culled in. A layer that
/// covers a square with opaque pixels hides every layer under it there, so
/// a stack of overlapping windows costs about the top window's pixels, not
/// every window's.
pub const TILE: u32 = 64;

/// The squares of one band culled at a time: a band wider than this many
/// squares is taken in parts.
pub const ROW: usize = 128;

/// Each square's cover in one band, as `band_covers` finds them.
pub type Covers = [Option<usize>; ROW];

/// Compose `rect` of `dst`: the background, every visible layer bottom to
/// top, then the arrow cursor at `cursor` when it is shown. The rectangle is
/// cut into `TILE` squares, each culled on its own: from the top layer that
/// covers the square with opaque pixels (`covers`) up, since nothing under
/// it shows, so the background and the layers under it are not drawn there,
/// and that layer is put down whole, its alpha not read. A layer a commit
/// drew whole is read for opacity the first time it would cover a square.
/// Each layer is drawn a band of squares at a time, in runs as long as the
/// cull allows, so the rows are still walked end to end. Every pixel comes
/// out as it would drawing every layer.
pub fn compose<K: SurfaceKernel>(
    dst: Surface,
    rect: Rect,
    s: Scene<'_, K>,
    cursor: Option<(u32, u32)>,
) {
    let up = curtain_rule::up(s.scene.layers());
    let in_frame = |l: &Layer| taken(l, s.ceiling, up, s.wallpaper);
    let mut layers = [(Layer::default(), Surface::default(), None); MAX_ATTACH];
    let count = visible_layers(s.scene, s.attach, s.kernel, s.damage, &mut layers);
    let drawn = &mut layers[..count];
    let (x1, y1) = (rect.x.saturating_add(rect.width), rect.y.saturating_add(rect.height));
    let part = TILE * ROW as u32;
    let mut y = rect.y;
    while y < y1 {
        let h = TILE.min(y1 - y);
        let mut x = rect.x;
        while x < x1 {
            let w = part.min(x1 - x);
            let band = Rect { x, y, width: w, height: h };
            let under = band_covers(band, drawn, s.scene, &in_frame);
            paint_band(dst, band, drawn, &under, &in_frame);
            x += w;
        }
        y += h;
    }
    if let Some((x, y)) = cursor {
        let drawn = layers.iter().take(count).map(|(l, _, _)| l).filter(|l| in_frame(l));
        let code = crate::state::cursor_pick::shape_at(drawn, x, y);
        let size = (dst.width, dst.height);
        crate::frame_pacer::cursor::blit_shape(dst.base_va, dst.stride, size, (x, y), code, rect);
    }
}

/// How layer `i` is drawn on a square whose cover is `under`.
#[derive(Clone, Copy, PartialEq)]
enum Ink {
    /// Under the cover: not drawn.
    Hidden,
    /// The cover: copied, its alpha not read.
    Copy,
    /// Over the cover, or no cover: mixed over what is there.
    Mix,
}

fn ink(i: usize, under: Option<usize>) -> Ink {
    match under {
        Some(u) if i < u => Ink::Hidden,
        Some(u) if i == u => Ink::Copy,
        _ => Ink::Mix,
    }
}

/// Each square's cover in one band of `rect`, at most `ROW` squares across
/// and one high, reading for opacity each layer a commit drew whole that the
/// search reaches. It reads only the layers' surfaces, never the canvas, so
/// every band's covers may be found before any band is painted.
pub fn band_covers(
    rect: Rect,
    drawn: &mut [Drawn],
    scene: &mut SceneTable,
    in_frame: &impl Fn(&Layer) -> bool,
) -> Covers {
    let mut under = [None; ROW];
    let n = rect.width.div_ceil(TILE) as usize;
    for (t, cover) in under.iter_mut().enumerate().take(n) {
        let x = rect.x + t as u32 * TILE;
        let square =
            Rect { x, y: rect.y, width: TILE.min(rect.x + rect.width - x), height: rect.height };
        *cover = top_cover(square, drawn, scene, in_frame);
    }
    under
}

/// One band painted from its covers: the background where none covers,
/// then each layer `in_frame` takes in runs of squares it is drawn the same
/// way on. It reads the layers and writes only the band's own rows of `dst`,
/// so bands that do not share a row may be painted at once.
pub fn paint_band(
    dst: Surface,
    rect: Rect,
    drawn: &[Drawn],
    under: &Covers,
    in_frame: &impl Fn(&Layer) -> bool,
) {
    let n = rect.width.div_ceil(TILE) as usize;
    let square = |t: usize| {
        let x = rect.x + t as u32 * TILE;
        Rect { x, y: rect.y, width: TILE.min(rect.x + rect.width - x), height: rect.height }
    };
    // The squares `from..to` as one rectangle.
    let run = |from: usize, to: usize| {
        let (a, b) = (square(from), square(to - 1));
        Rect { x: a.x, y: rect.y, width: b.x + b.width - a.x, height: rect.height }
    };
    let mut t = 0;
    while t < n {
        let from = t;
        while t < n && under[t].is_none() == under[from].is_none() {
            t += 1;
        }
        if under[from].is_none() {
            sw_blitter::fill_rect(dst, run(from, t), BACKGROUND_ARGB);
        }
    }
    for (i, (layer, src, content)) in drawn.iter().enumerate() {
        if !in_frame(layer) {
            continue;
        }
        let (x, y, w, h) = (layer.x, layer.y, layer.width, layer.height);
        let mut t = 0;
        while t < n {
            let (from, how) = (t, ink(i, under[t]));
            while t < n && ink(i, under[t]) == how {
                t += 1;
            }
            let clip = run(from, t);
            match how {
                Ink::Hidden => continue,
                // The cover's pixels are all opaque: copied, not mixed over
                // what the canvas held, which was not drawn this time.
                Ink::Copy => sw_blitter::composite_with(
                    dst,
                    *src,
                    (x, y, w, h),
                    clip,
                    sw_blitter::row::opaque_row,
                ),
                Ink::Mix => sw_blitter::composite_layer(dst, *src, x, y, w, h, clip),
            }
            if let Some(c) = content {
                super::content::draw(dst, layer, *c, clip);
            }
        }
    }
}

/// The top layer `in_frame` takes that covers `rect`, reading for opacity
/// each layer a commit drew whole on the way down.
fn top_cover(
    rect: Rect,
    drawn: &mut [Drawn],
    scene: &mut SceneTable,
    in_frame: &impl Fn(&Layer) -> bool,
) -> Option<usize> {
    for i in (0..drawn.len()).rev() {
        let (l, src, _) = &mut drawn[i];
        if !in_frame(l) || !spans(l, src, rect) {
            continue;
        }
        if l.unread {
            let opaque = every_alpha_255(src, l.width.min(src.width), l.height.min(src.height));
            scene.read(l.owner_pid, l.surface_handle, opaque);
            (l.opaque, l.unread) = (opaque, false);
        }
        if covers(l, src, rect) {
            return Some(i);
        }
    }
    None
}

/// Whether `layer`, drawn from `src`, puts an opaque pixel on every pixel of
/// `rect`: its last present said every pixel is opaque, or its pixels were
/// read so (state/hidden.rs takes the same word), its surface was painted,
/// and the part of the surface it draws holds the whole of `rect`.
pub fn covers(layer: &Layer, src: &Surface, rect: Rect) -> bool {
    layer.opaque && spans(layer, src, rect)
}

/// Whether the part of `src` that `layer` draws, at most the layer's box,
/// holds the whole of `rect`, and the surface was painted.
fn spans(layer: &Layer, src: &Surface, rect: Rect) -> bool {
    let (w, h) = (layer.width.min(src.width) as u64, layer.height.min(src.height) as u64);
    let (x0, y0) = (layer.x as u64, layer.y as u64);
    let (r0, r1) = (
        (rect.x as u64, rect.y as u64),
        (rect.x as u64 + rect.width as u64, rect.y as u64 + rect.height as u64),
    );
    layer.miss_count == 0
        && rect.width > 0
        && rect.height > 0
        && x0 <= r0.0
        && y0 <= r0.1
        && x0 + w >= r1.0
        && y0 + h >= r1.1
}

/// Every alpha byte of the `w` by `h` corner of `src` is 255; the first run
/// of pixels that is not ends the reading.
pub fn every_alpha_255(src: &Surface, w: u32, h: u32) -> bool {
    (0..h).all(|y| match src.row_start(y, 0, w) {
        Some(va) => {
            // SAFETY: `row_start` bounds checked the row for `w` pixels.
            let row = unsafe { core::slice::from_raw_parts(va as *const u32, w as usize) };
            row_opaque(row)
        }
        None => false,
    })
}

/// Pixels a row is read in at a time: their alpha bytes are joined with one
/// AND and tested once, which the compiler does a vector at a time. Tested
/// pixel by pixel, the first that was not opaque ending the reading, the read
/// was one pixel a step, and a window presented whole each frame, scrolled or
/// resized, was read whole each frame.
const RUN: usize = 32;

/// Every pixel of `row` has an alpha of 255.
fn row_opaque(row: &[u32]) -> bool {
    let mut runs = row.chunks_exact(RUN);
    let rest = runs.remainder();
    let joined = |px: &[u32]| px.iter().fold(u32::MAX, |a, &p| a & p) >> 24 == 0xFF;
    runs.all(joined) && joined(rest)
}
