// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The image viewer's two scalers: nearest neighbour takes each source
//! pixel to its block, bilinear keeps its ends at the source's ends and
//! copies a 1:1 placement exactly, and both clip to the window.

/* The scalers, beside the viewport the proof crate already mounts. */
#[path = "../../capsule_image_viewer/src/viewer"]
mod viewer {
    pub use apps_proofs::viewer::viewport;
    pub mod scale;
}

use viewer::scale::{draw_bilinear, draw_nn, Dst, Placement};

const A: u32 = 0xff10_2030;
const B: u32 = 0xffa0_b0c0;
const C: u32 = 0xff00_ff00;
const D: u32 = 0xffff_0000;

fn draw(w: u32, h: u32, src: &[u32], sw: u32, sh: u32, at: Placement, bilinear: bool) -> Vec<u32> {
    let mut px = vec![0u32; (w * h) as usize];
    let mut dst = Dst { px: &mut px, stride: w, w, h };
    match bilinear {
        true => draw_bilinear(&mut dst, src, sw, sh, &at),
        false => draw_nn(&mut dst, src, sw, sh, &at),
    }
    px
}

#[test]
fn nearest_takes_each_pixel_to_its_block() {
    let px = draw(4, 4, &[A, B, C, D], 2, 2, Placement { dx: 0, dy: 0, dw: 4, dh: 4 }, false);
    assert_eq!(px, [A, A, B, B, A, A, B, B, C, C, D, D, C, C, D, D]);
}

#[test]
fn both_clip_a_placement_past_the_window() {
    for bilinear in [false, true] {
        let px =
            draw(3, 2, &[A, B, C, D], 2, 2, Placement { dx: -2, dy: 1, dw: 8, dh: 4 }, bilinear);
        assert!(px[..3].iter().all(|&p| p == 0), "the row above the placement is untouched");
        assert!(px[3..].iter().all(|&p| p != 0), "the rows it covers are drawn");
    }
}

#[test]
fn bilinear_keeps_its_ends_and_copies_one_to_one() {
    let px = draw(8, 1, &[A, B], 2, 1, Placement { dx: 0, dy: 0, dw: 8, dh: 1 }, true);
    assert_eq!((px[0], px[7]), (A, B), "the ends are the source's ends");
    let red: Vec<u32> = px.iter().map(|p| p >> 16 & 0xff).collect();
    assert!(red.windows(2).all(|w| w[0] <= w[1]), "a ramp between them: {red:?}");
    let same = draw(2, 2, &[A, B, C, D], 2, 2, Placement { dx: 0, dy: 0, dw: 2, dh: 2 }, true);
    assert_eq!(same, [A, B, C, D]);
}

#[test]
fn bilinear_mixes_its_neighbours_across_and_down() {
    let mixed = |p: u32| p != A && p != B && p != 0;
    let across = draw(8, 1, &[A, B], 2, 1, Placement { dx: 0, dy: 0, dw: 8, dh: 1 }, true);
    assert!(mixed(across[3]), "across: {:08x}", across[3]);
    let down = draw(1, 8, &[A, B], 1, 2, Placement { dx: 0, dy: 0, dw: 1, dh: 8 }, true);
    assert!(mixed(down[3]), "down: {:08x}", down[3]);
}
