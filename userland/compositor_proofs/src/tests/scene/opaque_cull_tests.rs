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

//! What is under an opaque layer is not drawn (frame_pacer/compose.rs
//! `covers`), and the frame is the same: random desks of layers, some
//! presented opaque with every pixel opaque, some translucent, some on a
//! surface smaller than their box, each rectangle composed against the
//! compose that drew the background and every layer under it too.

use crate::attach::AttachCache;
use crate::bench::kernel::MemKernel;
use crate::damage::{DamageAccumulator, Rect};
use crate::frame_pacer::compose::{compose, covers, Scene, BACKGROUND_ARGB};
use crate::scene::{Layer, SceneTable};
use crate::scene_submit::submit_layer;
use crate::sw_blitter::{self, Surface};
use crate::visible::visible_layers;

use super::frame_util::{layer, Rng};

const W: u32 = 96;
const H: u32 = 64;

fn screen(px: &mut [u32]) -> Surface {
    Surface {
        base_va: px.as_mut_ptr() as u64,
        stride: W * 4,
        width: W,
        height: H,
        byte_len: px.len() as u64 * 4,
    }
}

/// The compose before: the background, then every visible layer.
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

#[test]
fn a_frame_drawn_from_the_top_opaque_cover_is_the_whole_frame() {
    let mut culled = 0;
    for seed in 1..=200u64 {
        let mut rng = Rng::new(seed);
        let (mut scene, mut attach, mut kernel) =
            (SceneTable::new(), AttachCache::new(), MemKernel::default());
        for owner in 1..=1 + rng.below(5) {
            let (w, h) = (4 + rng.below(W), 4 + rng.below(H));
            let (x, y) = (rng.below(W), rng.below(H));
            let opaque = rng.below(2) == 0;
            // A surface a third of the time smaller than the layer's box.
            let (sw, sh) =
                if rng.below(3) == 0 { (1 + rng.below(w), 1 + rng.below(h)) } else { (w, h) };
            let tint = rng.below(0xFF_FFFF);
            let alpha = if opaque { 0xFF } else { [0x00, 0x40, 0xC0, 0xFF][rng.below(4) as usize] };
            kernel.register(owner as u64, sw, sh, move |px, py| {
                (alpha << 24) | (tint ^ (px * 7 + py * 13)) & 0xFF_FFFF
            });
            let l = Layer {
                surface_handle: owner as u64,
                ..layer(owner, x, y, w, h, 1 + rng.below(3))
            };
            submit_layer(&mut scene, l).expect("room");
            scene.set_opaque(owner, owner as u64, opaque);
        }
        for _ in 0..8 {
            // Small rectangles half the time, as damage mostly is: those a layer covers.
            let k = if rng.below(2) == 0 { 6 } else { 1 };
            let (rw, rh) = (1 + rng.below(W / k), 1 + rng.below(H / k));
            let rect = Rect { x: rng.below(W), y: rng.below(H), width: rw, height: rh };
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
            assert!(
                got == want,
                "seed {seed}: rect {},{} {}x{} composed differently",
                rect.x,
                rect.y,
                rect.width,
                rect.height
            );
            let mut layers =
                [(Layer::default(), Surface::default(), None); crate::attach::MAX_ATTACH];
            let n = visible_layers(&mut scene, &mut attach, &mut kernel, &mut damage, &mut layers);
            culled += layers[..n].iter().any(|(l, src, _)| covers(l, src, rect)) as u32;
        }
    }
    assert!(culled > 100, "the cover was taken in only {culled} rectangles");
}

#[test]
fn a_layer_covers_only_with_opaque_pixels_over_all_of_the_rect() {
    let src = Surface { base_va: 0, stride: 40, width: 10, height: 10, byte_len: 400 };
    let l = Layer { opaque: true, ..layer(1, 5, 5, 10, 10, 2) };
    let inside = Rect { x: 6, y: 6, width: 9, height: 9 };
    assert!(covers(&l, &src, inside));
    assert!(
        !covers(&Layer { opaque: false, ..l }, &src, inside),
        "a present that did not say opaque"
    );
    assert!(
        !covers(&Layer { miss_count: 1, ..l }, &src, inside),
        "a surface that missed its paint"
    );
    assert!(!covers(&l, &src, Rect { width: 10, ..inside }), "one column past its box");
    let small = Surface { width: 8, ..src };
    assert!(!covers(&l, &small, inside), "a surface narrower than its box leaves the rest undrawn");
    assert!(!covers(&l, &src, Rect { width: 0, ..inside }), "an empty rect is covered by nothing");
}

/// One frame of `rect` composed now and by the compose that drew every layer.
fn frame_and_reference(
    scene: &mut SceneTable,
    attach: &mut AttachCache,
    kernel: &mut MemKernel,
    rect: Rect,
) -> (Vec<u32>, Vec<u32>) {
    let (mut got, mut want) =
        (vec![0x1234_5678u32; (W * H) as usize], vec![0x1234_5678u32; (W * H) as usize]);
    let mut damage = DamageAccumulator::new();
    let s =
        Scene { scene, attach, kernel, damage: &mut damage, ceiling: u32::MAX, wallpaper: None };
    compose(screen(&mut got), rect, s, None);
    every_layer(screen(&mut want), rect, scene, attach, kernel);
    (got, want)
}

fn wall(scene: &SceneTable) -> Layer {
    *scene.layers().find(|l| l.owner_pid == 1).expect("the wallpaper")
}

/// A wallpaper that commits its whole surface and never presents: read for
/// opacity on the first frame it covers, opaque while every alpha byte is
/// 255, and not once a commit leaves one pixel less.
#[test]
fn a_layer_drawn_whole_is_read_for_opacity_once() {
    let (mut scene, mut attach, mut kernel) =
        (SceneTable::new(), AttachCache::new(), MemKernel::default());
    kernel.register(1, W, H, |x, y| 0xFF00_0000 | (x * 3 + y * 5) & 0xFF_FFFF);
    submit_layer(&mut scene, layer(1, 0, 0, W, H, 0)).expect("room");
    kernel.register(2, 20, 10, |x, _| 0x8040_6080 | x);
    submit_layer(&mut scene, layer(2, 30, 20, 20, 10, 2)).expect("room");
    let whole = Rect { x: 0, y: 0, width: W, height: H };
    // A commit of all of it: read on the next frame that it covers.
    scene.drew(1, |_| true, |l| l.width == W);
    assert!(wall(&scene).unread && !wall(&scene).opaque);
    let rect = Rect { x: 25, y: 15, width: 30, height: 20 };
    let (got, want) = frame_and_reference(&mut scene, &mut attach, &mut kernel, rect);
    assert!(got == want, "the frame after the read");
    assert!(wall(&scene).opaque && !wall(&scene).unread, "read once, opaque");
    let (got, want) = frame_and_reference(&mut scene, &mut attach, &mut kernel, whole);
    assert!(got == want, "a frame from the cover up");
    // One translucent pixel, committed whole: read again, not opaque.
    kernel.pixels(1).expect("surface")[(10 * W + 40) as usize] = 0x80FF_0000;
    scene.drew(1, |_| true, |l| l.width == W);
    let (got, want) = frame_and_reference(&mut scene, &mut attach, &mut kernel, whole);
    assert!(got == want, "the pixel mixed over the background, as before");
    assert!(!wall(&scene).opaque && !wall(&scene).unread);
    // A commit of a part says nothing to read: not opaque until a whole one.
    kernel.pixels(1).expect("surface")[(10 * W + 40) as usize] = 0xFFFF_0000;
    scene.drew(1, |_| true, |_| false);
    let (got, want) = frame_and_reference(&mut scene, &mut attach, &mut kernel, whole);
    assert!(got == want);
    assert!(!wall(&scene).opaque && !wall(&scene).unread, "a part is not read");
}

/// A layer that is translucent somewhere, committed whole, is read and never
/// taken as a cover; one that is not over the rectangle is not read at all.
#[test]
fn a_translucent_layer_is_read_and_drawn_as_before() {
    for seed in 1..=60u64 {
        let mut rng = Rng::new(seed);
        let (mut scene, mut attach, mut kernel) =
            (SceneTable::new(), AttachCache::new(), MemKernel::default());
        let hole = (rng.below(W), rng.below(H));
        kernel.register(
            1,
            W,
            H,
            move |x, y| if (x, y) == hole { 0x0000_0000 } else { 0xFF10_2030 ^ (x + y) },
        );
        submit_layer(&mut scene, layer(1, 0, 0, W, H, 0)).expect("room");
        scene.drew(1, |_| true, |_| true);
        let rect = Rect { x: rng.below(W - 8), y: rng.below(H - 8), width: 8, height: 8 };
        let (got, want) = frame_and_reference(&mut scene, &mut attach, &mut kernel, rect);
        assert!(got == want, "seed {seed}");
        assert!(!wall(&scene).opaque, "seed {seed}: a hole at {hole:?} is not opaque");
    }
}
