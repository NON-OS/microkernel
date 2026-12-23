// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The cover's floor lines open out even on a small cover, where the first
//! gap is one pixel, and the settings volume slider keeps its width cap in
//! a wide window.

use apps_proofs::audio_rungs::rungs;
use apps_proofs::audio_ui::geometry::{page, shell};
use apps_proofs::audio_ui::screen::settings;
use nonos_toolkit::design::scale::{scale, set_scale};

#[test]
fn the_floor_lines_open_out_on_a_small_cover() {
    let lines = rungs(0, 200, 20);
    let gaps: Vec<i32> = lines.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(gaps.len() >= 3, "{lines:?}");
    assert!(gaps.windows(2).all(|g| g[1] > g[0]), "each gap wider than the last: {gaps:?}");
}

#[test]
fn the_volume_slider_keeps_its_width_cap() {
    set_scale(4);
    let p = page(&shell(scale().px(3000), scale().px(1200)));
    let v = settings::volume_rect(p);
    assert!(v.w > 0 && v.w <= scale().px(220) as i32, "slider {} wide", v.w);
}
