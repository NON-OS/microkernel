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
//! Nothing at the top centre overlaps: while a recording is replayed, the
//! The display at 2x: at 3840x2160 the skeleton sets 2x, and every panel
//! then takes twice the pixels it takes at 1920x1080, so the HUD keeps its
//! size to the eye and its layout holds. The scale is per process, so the
//! test runs itself again in a process of its own, where no other test reads
//! the scale while it changes.

use std::process::Command;

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::{Bounds, Playhead};
use nonos_city::{render, Frame, Stats};
use nonos_toolkit::design::scale::set_scale;

use super::city::hud::{self, foot, layout, Hud, Slider};
use super::city::mode::Mode;

/// Pixels the HUD changes at `w`x`h`, in Watch with the legend, Command and
/// Spectate.
fn drawn(w: u32, h: u32) -> Vec<usize> {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let mut bare = vec![0u32; (w * h) as usize];
    render(&city, city.t_ms, &mut Frame::new(&mut bare, w as usize, w, h).expect("a frame"));
    let bounds = Bounds { clock: city.t_ms, first: 0, end: city.t_ms };
    let slider = Slider { playhead: Playhead::Live, bounds, label: "This machine" };
    let modes = [(Mode::Watch, true), (Mode::Command, false), (Mode::Spectate, false)];
    modes
        .iter()
        .map(|&(mode, legend)| {
            let mut px = bare.clone();
            let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
            let hud = Hud { mode, legend, ..Hud::new() };
            hud::paint(&mut fb, &hud, &Stats::of(&city), &city, &slider, None, 0);
            px.iter().zip(&bare).filter(|(a, b)| a != b).count()
        })
        .collect()
}

/// What the display lays out at one size, under the scale set for it.
fn laid_out(w: u32, h: u32) -> Vec<u32> {
    let mut px = vec![0u32; (w * h) as usize];
    let fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    let b = layout::banner(&fb, "0123456789abcdef.nevl");
    let (s, t) = (layout::street(w, true, true), layout::spectate(w, true));
    vec![foot(), layout::top_centre(true), s.1, s.2, s.3, t.1, t.2, t.3, b.1, b.3]
}

/// Set in the process the test starts for itself.
const ALONE: &str = "CITY_HUD_SCALE_ALONE";

#[test]
fn at_2x_every_panel_is_twice_its_1x_size_and_still_apart() {
    if std::env::var_os(ALONE).is_none() {
        let me = std::env::current_exe().expect("the test binary's path");
        let name = "scaled::at_2x_every_panel_is_twice_its_1x_size_and_still_apart";
        let run = Command::new(me).args([name, "--exact"]).env(ALONE, "1").output();
        let run = run.expect("the test binary runs again");
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    set_scale(4);
    let one = laid_out(1920, 1080);
    let one_drawn = drawn(1920, 1080);
    set_scale(8);
    let two = laid_out(3840, 2160);
    assert_eq!(two, one.iter().map(|v| v * 2).collect::<Vec<_>>(), "1x {one:?}");
    let mut px = vec![0u32; 3840 * 2160];
    let fb = PaintBuffer { pixels: &mut px, stride_words: 3840, width: 3840, height: 2160 };
    let b = layout::banner(&fb, "0123456789abcdef.nevl");
    for c in [layout::street(3840, true, true), layout::spectate(3840, true)] {
        assert!(b.1 + b.3 <= c.1, "banner {b:?} over caption {c:?}");
    }
    let two_drawn = drawn(3840, 2160);
    for (mode, (a, b)) in one_drawn.iter().zip(&two_drawn).enumerate() {
        let ratio = *b as f64 / *a as f64;
        assert!((3.6..4.4).contains(&ratio), "mode {mode}: {a} pixels at 1x, {b} at 2x");
    }
}
