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
use crate::state::damage::{DamageAccumulator, Rect};
use crate::state::scene::{Layer, SceneTable};
use crate::state::visible::visible_layers;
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
}

/// Compose `rect` of `dst`: the background, every visible layer bottom to
/// top, then the arrow cursor at `cursor` when it is shown. From the top
/// layer that covers `rect` with opaque pixels (`covers`) up: nothing under
/// it shows, so the background and the layers under it are not drawn, and
/// that layer is put down whole, its alpha not read. A layer a commit drew
/// whole is read for opacity the first time it would cover a rectangle.
pub fn compose<K: SurfaceKernel>(
    dst: Surface,
    rect: Rect,
    s: Scene<'_, K>,
    cursor: Option<(u32, u32)>,
) {
    let mut layers = [(Layer::default(), Surface::default(), None); MAX_ATTACH];
    let count = visible_layers(s.scene, s.attach, s.kernel, s.damage, &mut layers);
    let drawn = &mut layers[..count];
    let mut under = None;
    for i in (0..drawn.len()).rev() {
        let (l, src, _) = &mut drawn[i];
        if l.z >= s.ceiling || !spans(l, src, rect) {
            continue;
        }
        if l.unread {
            let opaque = every_alpha_255(src, l.width.min(src.width), l.height.min(src.height));
            s.scene.read(l.owner_pid, l.surface_handle, opaque);
            (l.opaque, l.unread) = (opaque, false);
        }
        if covers(l, src, rect) {
            under = Some(i);
            break;
        }
    }
    if under.is_none() {
        sw_blitter::fill_rect(dst, rect, BACKGROUND_ARGB);
    }
    let from = under.unwrap_or(0);
    for (i, (layer, src, content)) in drawn.iter().enumerate().skip(from) {
        if layer.z >= s.ceiling {
            continue;
        }
        let (x, y, w, h) = (layer.x, layer.y, layer.width, layer.height);
        if Some(i) == under {
            // The cover's pixels are all opaque: copied, not mixed over what
            // the canvas held, which was not drawn this time.
            sw_blitter::composite_with(dst, *src, (x, y, w, h), rect, sw_blitter::row::opaque_row);
        } else {
            sw_blitter::composite_layer(dst, *src, x, y, w, h, rect);
        }
        if let Some(c) = content {
            super::content::draw(dst, layer, *c, rect);
        }
    }
    if let Some((x, y)) = cursor {
        let drawn = layers.iter().take(count).map(|(l, _, _)| l).filter(|l| l.z < s.ceiling);
        let code = crate::state::cursor_pick::shape_at(drawn, x, y);
        let size = (dst.width, dst.height);
        crate::frame_pacer::cursor::blit_shape(dst.base_va, dst.stride, size, (x, y), code, rect);
    }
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

/// Every alpha byte of the `w` by `h` corner of `src` is 255; the first that
/// is not ends the reading.
pub fn every_alpha_255(src: &Surface, w: u32, h: u32) -> bool {
    (0..h).all(|y| match src.row_start(y, 0, w) {
        // SAFETY: `row_start` bounds checked the row for `w` pixels.
        Some(va) => unsafe { core::slice::from_raw_parts(va as *const u32, w as usize) }
            .iter()
            .all(|&p| p >> 24 == 0xFF),
        None => false,
    })
}
