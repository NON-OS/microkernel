// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A cover scales down only while both of its sides still reach the
//! target, and one decoded to exactly the pixel cap is kept.

use crate::library::cover_plan::{plan, MAX_PIXELS, TARGET};

#[test]
fn a_cover_scales_down_while_both_sides_reach_the_target() {
    let t = TARGET;
    for (w, h) in [(2 * t, 4 * t), (4 * t, 2 * t), (2 * t, 2 * t)] {
        assert_eq!(plan(w, h, &[0; 4]).map(|p| p.shift), Some(1), "{w}x{h}");
    }
    assert_eq!(plan(2 * t - 1, 4 * t, &[0; 4]).map(|p| p.shift), Some(0), "a side short of it");
}

#[test]
fn a_cover_at_exactly_the_pixel_cap_is_kept() {
    let p = plan(16_384, 16_384, &[0; 4]).expect("decoded at 1/8");
    assert_eq!((p.shift, p.w * p.h), (3, MAX_PIXELS));
}
