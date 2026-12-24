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

//! The display at every text size: its type grows with the chosen size, and
//! every row, pill and panel the type sits in grows with it
//! (capsule_city/src/city/hud/style.rs `px`), so the seven rows of the
//! numbers panel stay seven lines apart. The size is per process, so the
//! test runs itself again in a process of its own, where no other test reads
//! it while it changes.

use std::process::Command;

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::ttf::text_scale::{set_steps, step_count};

use super::city::hud::{self, Hud};
use super::city::mode::Mode;
use super::shots::slider;

const W: u32 = 1920;
const H: u32 = 1080;

/// The display in Watch, drawn on black at the size chosen.
fn watch(steps: u8) -> Vec<u32> {
    set_steps(steps);
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let mut px = vec![0xFF00_0000u32; (W * H) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: W, width: W, height: H };
    let live = slider(&city, nonos_city::recorder::Playhead::Live);
    hud::paint(
        &mut fb,
        &Hud { mode: Mode::Watch, ..Hud::new() },
        &nonos_city::Stats::of(&city),
        &city,
        &live,
        None,
        0,
    );
    px
}

/// Whether a pixel is type or a dot, not the glass behind it.
fn ink(p: u32) -> bool {
    let (r, g, b) = ((p >> 16) & 0xFF, (p >> 8) & 0xFF, p & 0xFF);
    r * 3 + g * 6 + b > 0x70 * 10
}

/// The bands of rows with type in them, between the top of the screen and
/// the slider, in the right third, where the numbers panel is in Watch.
fn lines(px: &[u32]) -> usize {
    let (x0, x1) = (W * 2 / 3, W - 1);
    let inked = |y: u32| (x0..x1).any(|x| ink(px[(y * W + x) as usize]));
    let mut bands = 0;
    let mut was = false;
    for y in 0..H / 2 {
        let now = inked(y);
        bands += usize::from(now && !was);
        was = now;
    }
    bands
}

/// Set in the process the test starts for itself.
const ALONE: &str = "CITY_HUD_TEXT_SIZES_ALONE";

#[test]
fn at_every_text_size_the_numbers_stay_seven_lines() {
    if std::env::var_os(ALONE).is_none() {
        let me = std::env::current_exe().expect("the test binary's path");
        let name = "text_sizes::at_every_text_size_the_numbers_stay_seven_lines";
        let run = Command::new(me).args([name, "--exact"]).env(ALONE, "1").output();
        let run = run.expect("the test binary runs again");
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    set_scale(4);
    for steps in 0..step_count() {
        let px = watch(steps);
        assert_eq!(lines(&px), 7, "text size {steps}: the numbers' rows ran together");
    }
    set_steps(1);
}
