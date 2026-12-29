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

//! The City in a narrow window, such as half a screen the window manager
//! tiles, at every text size (hud/top.rs, hud/slider.rs). The card of the
//! modes is no wider than the window, and where its chips have no room on
//! one row they take two; the slider puts its words under the track where
//! beside it they would run past the glass. Every word stays inside, the
//! card and the slider never meet, and below 1280 wide the card keeps
//! clear of the numbers wherever the window holds both side by side. From 1280 wide up, at every size,
//! both stand as they always have. Three frames at 640x720 at Larger, Very
//! large and Largest are held to one SHA-256 each. The text size is per
//! process, so the test runs itself again in a process of its own.

use std::process::Command;

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::Playhead;
use nonos_city::{render, Frame, Stats};
use nonos_hash::Sha256;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::ttf::text_scale::set_steps;

use super::city::hud::style::{margin, pad, px, small};
use super::city::hud::{self, keys, slider, top, Hud};
use super::city::mode::Mode;
use super::png;
use super::shots::slider as live_slider;

/// Every width from 480 to 1920 in steps of 16, and 1366.
fn widths() -> impl Iterator<Item = u32> {
    (480..=1920).step_by(16).chain([1366])
}

fn check(w: u32, h: u32, steps: u8) {
    let say = format!("{w}x{h} size {steps}");
    let mut buf = vec![0u32; (w * h) as usize];
    let fb = PaintBuffer { pixels: &mut buf, stride_words: w, width: w, height: h };
    let card = top::width(w);
    assert!(card + 2 * margin() <= w, "{say}: the card is wider than the window");
    let numbers_x = w.saturating_sub(margin() + hud::numbers::width());
    if w < 1280 && numbers_x >= 2 * margin() + px(260) {
        assert!(margin() + card + margin() <= numbers_x, "{say}: the card meets the numbers");
    }
    assert!(top::words_end(&fb) + pad() <= margin() + card, "{say}: a chip past the card");
    let slider_y = h - margin() - slider::height(w) - px(keys::band(w));
    assert!(margin() + top::height(w) < slider_y, "{say}: the card meets the slider");
    let inner = (w - 2 * margin() - 2 * pad()) as i32;
    let words = [slider::KEYS, "This machine", "Recording", "Visiting, read-only"];
    if slider::stacked(w) {
        let lines = super::city::hud::words::lines(slider::KEYS, inner);
        assert!(lines.iter().all(|l| fb.measure_ttf(l, small()) <= inner), "{say}: {lines:?}");
        assert!(words.iter().all(|t| fb.measure_ttf(t, small()) <= inner), "{say}");
    } else {
        // Beside the track, from its end to the glass's edge.
        let track_end = w - margin() - pad() - px(170);
        let room = (w - margin()) as i32 - (track_end + px(16)) as i32;
        assert!(words.iter().all(|t| fb.measure_ttf(t, small()) <= room), "{say}");
    }
    if w >= 1280 {
        assert!(!slider::stacked(w), "{say}: the slider stacked");
        assert_eq!(top::height(w), px(92), "{say}: the chips took two rows");
        assert_eq!(slider::height(w), px(54), "{say}");
    }
}

fn frame(steps: u8) -> Vec<u32> {
    set_steps(steps);
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let (w, h) = (640u32, 720u32);
    let hud = Hud { mode: Mode::Command, picked: 3, look: "ASCII city", ..Hud::new() };
    let mut px = vec![0u32; (w * h) as usize];
    render(&city, city.t_ms, &mut Frame::new(&mut px, w as usize, w, h).unwrap());
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    let live = live_slider(&city, Playhead::Live);
    hud::paint(&mut fb, &hud, &Stats::of(&city), &city, &live, None, 0);
    px
}

fn digest(px: &[u32]) -> String {
    let mut hash = Sha256::new();
    px.iter().for_each(|p| hash.update(&p.to_le_bytes()));
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// Command at 640x720, at Larger, Very large and Largest.
const GOLDEN: [&str; 3] = [
    "aee7f561a5966770244ac978c5f60bee3738fef645b0d66321eb84d43413fd9b",
    "1ac4c161052ab739613db25491dcdcb458ab4841cdc7c980420c97d7963a8e93",
    "3ad246ce440251e18174e122c0070fff7349e1e415c5c59ca374633309cc25ac",
];

const ALONE: &str = "CITY_TILE_SIZES_ALONE";

#[test]
fn in_a_narrow_window_the_modes_and_the_slider_stay_inside() {
    if std::env::var_os(ALONE).is_none() {
        let me = std::env::current_exe().expect("the test binary's path");
        let name = "tile_sizes::in_a_narrow_window_the_modes_and_the_slider_stay_inside";
        let run = Command::new(me).args([name, "--exact"]).env(ALONE, "1").output();
        let run = run.expect("the test binary runs again");
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(run.status.success() && said.contains("1 passed"), "{said}");
        return;
    }
    set_scale(4);
    for steps in 0..8u8 {
        set_steps(steps);
        for w in widths() {
            for h in [720, 768, 1080] {
                check(w, h, steps);
            }
        }
    }
    let mut sums = Vec::new();
    for steps in [5, 6, 7] {
        let px = frame(steps);
        png::save(&format!("city_hud_tile_size{steps}_640x720"), &px, 640);
        sums.push(digest(&px));
    }
    set_steps(1);
    assert_eq!(sums, GOLDEN.map(String::from).to_vec(), "the three frames");
}
