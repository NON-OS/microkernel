// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A ground built for one window size blits into a buffer of another: a
//! smaller one takes its top-left corner row by row, a larger one keeps the
//! pixels past the ground as they were.

use apps_proofs::audio_ui::shell::ground::Ground;
use nonos_app_skeleton::PaintBuffer;

const MARK: u32 = 0x1234_5678;

fn blit(g: &Ground, w: u32, h: u32) -> Vec<u32> {
    let mut px = vec![MARK; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    g.blit(&mut fb);
    px
}

#[test]
fn a_smaller_buffer_takes_the_corner_row_by_row() {
    let g = Ground::build(100, 80);
    let full = blit(&g, 100, 80);
    let small = blit(&g, 60, 40);
    for y in 0..40 {
        assert_eq!(small[y * 60..y * 60 + 60], full[y * 100..y * 100 + 60], "row {y}");
    }
}

#[test]
fn a_larger_buffer_keeps_what_lies_past_the_ground() {
    let g = Ground::build(100, 80);
    let full = blit(&g, 100, 80);
    let big = blit(&g, 140, 120);
    for y in 0..120 {
        for x in 0..140 {
            let want = if x < 100 && y < 80 { full[y * 100 + x] } else { MARK };
            assert_eq!(big[y * 140 + x], want, "at {x},{y}");
        }
    }
}
