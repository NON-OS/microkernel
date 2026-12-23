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
/// it shows, so the background and the layers under it are not drawn.
pub fn compose<K: SurfaceKernel>(
    dst: Surface,
    rect: Rect,
    s: Scene<'_, K>,
    cursor: Option<(u32, u32)>,
) {
    let mut layers = [(Layer::default(), Surface::default(), None); MAX_ATTACH];
    let count = visible_layers(s.scene, s.attach, s.kernel, s.damage, &mut layers);
    let drawn = &layers[..count];
    let under = drawn.iter().rposition(|(l, src, _)| l.z < s.ceiling && covers(l, src, rect));
    if under.is_none() {
        sw_blitter::fill_rect(dst, rect, BACKGROUND_ARGB);
    }
    let from = under.unwrap_or(0);
    for (layer, src, content) in drawn[from..].iter().filter(|(l, _, _)| l.z < s.ceiling) {
        sw_blitter::composite_layer(dst, *src, layer.x, layer.y, layer.width, layer.height, rect);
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
/// `rect`: its last present said every pixel is opaque (state/hidden.rs
/// takes the same word), its surface was painted, and the part of the
/// surface it draws, at most the layer's box, holds the whole of `rect`.
pub fn covers(layer: &Layer, src: &Surface, rect: Rect) -> bool {
    let (w, h) = (layer.width.min(src.width) as u64, layer.height.min(src.height) as u64);
    let (x0, y0) = (layer.x as u64, layer.y as u64);
    let (r0, r1) = (
        (rect.x as u64, rect.y as u64),
        (rect.x as u64 + rect.width as u64, rect.y as u64 + rect.height as u64),
    );
    layer.opaque
        && layer.miss_count == 0
        && rect.width > 0
        && rect.height > 0
        && x0 <= r0.0
        && y0 <= r0.1
        && x0 + w >= r1.0
        && y0 + h >= r1.1
}
