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

//! A damaged rectangle is culled a square at a time (frame_pacer/compose.rs
//! `TILE`): under a stack of overlapping opaque windows, a square one window
//! covers draws nothing beneath it, though no window covers the rectangle.
//! Random desks of up to thirty windows on a screen many squares across,
//! opaque, translucent, opaque with one translucent pixel, and on surfaces
//! smaller or larger than their boxes, each rectangle composed against the
//! compose that drew the background and every layer under it too.

use crate::attach::AttachCache;
use crate::bench::kernel::MemKernel;
use crate::damage::{DamageAccumulator, Rect};
use crate::frame_pacer::compose::{compose, covers, Scene, BACKGROUND_ARGB, TILE};
use crate::scene::{Layer, SceneTable};
use crate::scene_submit::submit_layer;
use crate::sw_blitter::{self, Surface};
use crate::visible::visible_layers;

use super::frame_util::{layer, Rng};

const W: u32 = 640;
const H: u32 = 400;

fn screen(px: &mut [u32]) -> Surface {
    Surface {
        base_va: px.as_mut_ptr() as u64,
        stride: W * 4,
        width: W,
        height: H,
        byte_len: px.len() as u64 * 4,
    }
}

/// The compose with no cull: the background, then every visible layer.
fn every_layer(
    dst: Surface,
    rect: Rect,
    scene: &mut SceneTable,
    attach: &mut AttachCache,
    kernel: &mut MemKernel,
) {
    let mut damage = DamageAccumulator::new();
    sw_blitter::fill_rect(dst, rect, BACKGROUND_ARGB);
    let mut layers = [(Layer::default(), Surface::default(), None); crate::attach::MAX_ATTACH];
    let n = visible_layers(scene, attach, kernel, &mut damage, &mut layers);
    for (l, src, _) in layers.iter().take(n) {
        sw_blitter::composite_layer(dst, *src, l.x, l.y, l.width, l.height, rect);
    }
}

/// A desk of windows: opaque most of the time, each its own program.
fn desk(rng: &mut Rng) -> (SceneTable, AttachCache, MemKernel) {
    let (mut scene, attach, mut kernel) =
        (SceneTable::new(), AttachCache::new(), MemKernel::default());
    for owner in 1..=1 + rng.below(30) {
        let (w, h) = (8 + rng.below(W / 2), 8 + rng.below(H / 2));
        let (x, y) = (rng.below(W - w / 2), rng.below(H - h / 2));
        let kind = rng.below(4);
        let (sw, sh) = match rng.below(4) {
            0 => (1 + rng.below(w), 1 + rng.below(h)),
            1 => (w + rng.below(40), h + rng.below(40)),
            _ => (w, h),
        };
        let tint = rng.below(0xFF_FFFF);
        kernel.register(owner as u64, sw, sh, move |px, py| {
            let alpha = match kind {
                // Translucent all over.
                0 => (px * 5 + py * 3) & 0xFF,
                // Opaque but for the one pixel at its middle.
                1 if px == sw / 2 && py == sh / 2 => 0x80,
                _ => 0xFF,
            };
            (alpha << 24) | (tint ^ (px * 7 + py * 13)) & 0xFF_FFFF
        });
        let l = Layer { surface_handle: owner as u64, ..layer(owner, x, y, w, h, 2) };
        submit_layer(&mut scene, l).expect("room");
        // Opaque as presented for the opaque ones; the rest are read on
        // the first frame they would cover a square.
        if kind >= 2 {
            scene.set_opaque(owner, owner as u64, true);
        } else {
            scene.drew(owner, |_| true, |_| true);
        }
    }
    (scene, attach, kernel)
}

#[test]
fn a_stack_of_windows_culled_a_square_at_a_time_is_the_whole_frame() {
    let mut squares = 0;
    for seed in 1..=120u64 {
        let mut rng = Rng::new(seed);
        let (mut scene, mut attach, mut kernel) = desk(&mut rng);
        for k in 0..6 {
            let rect = if k == 0 {
                Rect { x: 0, y: 0, width: W, height: H }
            } else {
                let (x, y) = (rng.below(W), rng.below(H));
                Rect { x, y, width: 1 + rng.below(W - x), height: 1 + rng.below(H - y) }
            };
            let (mut got, mut want) =
                (vec![0x1234_5678u32; (W * H) as usize], vec![0x1234_5678u32; (W * H) as usize]);
            let mut damage = DamageAccumulator::new();
            let s = Scene {
                scene: &mut scene,
                attach: &mut attach,
                kernel: &mut kernel,
                damage: &mut damage,
                ceiling: u32::MAX,
                wallpaper: None,
            };
            compose(screen(&mut got), rect, s, None);
            every_layer(screen(&mut want), rect, &mut scene, &mut attach, &mut kernel);
            if let Some(at) = got.iter().zip(&want).position(|(a, b)| a != b) {
                panic!(
                    "seed {seed}: rect {},{} {}x{} differs at {},{}",
                    rect.x,
                    rect.y,
                    rect.width,
                    rect.height,
                    at as u32 % W,
                    at as u32 / W
                );
            }
            squares += culled_squares(&mut scene, &mut attach, &mut kernel, rect);
        }
    }
    // The squares a window covered though none covered their rectangle.
    assert!(squares > 1000, "a square was culled on its own only {squares} times");
}

/// The squares of `rect` that a window covers where no window covers all of
/// `rect`: the ones only a cull a square at a time leaves undrawn beneath.
fn culled_squares(
    scene: &mut SceneTable,
    attach: &mut AttachCache,
    kernel: &mut MemKernel,
    rect: Rect,
) -> u32 {
    let mut damage = DamageAccumulator::new();
    let mut layers = [(Layer::default(), Surface::default(), None); crate::attach::MAX_ATTACH];
    let n = visible_layers(scene, attach, kernel, &mut damage, &mut layers);
    let drawn = &layers[..n];
    if drawn.iter().any(|(l, src, _)| covers(l, src, rect)) {
        return 0;
    }
    let mut count = 0;
    for y in (rect.y..rect.y + rect.height).step_by(TILE as usize) {
        for x in (rect.x..rect.x + rect.width).step_by(TILE as usize) {
            let w = TILE.min(rect.x + rect.width - x);
            let h = TILE.min(rect.y + rect.height - y);
            let square = Rect { x, y, width: w, height: h };
            count += drawn.iter().any(|(l, src, _)| covers(l, src, square)) as u32;
        }
    }
    count
}
