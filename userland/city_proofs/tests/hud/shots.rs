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
//! The fixture city with its display in Watch, Command and Spectate, and
//! with the legend open, drawn as the capsule draws a frame.

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::recorder::{Bounds, Playhead};
use nonos_city::{render, City, Frame, Stats};

use super::city::hud::{self, Hud, Slider};
use super::city::mode::Mode;
use super::png;

pub fn slider(city: &City, playhead: Playhead) -> Slider<'static> {
    let bounds = Bounds { clock: city.t_ms, first: 0, end: city.t_ms };
    Slider { playhead, bounds, label: "This machine" }
}

fn frame(city: &City, hud: &Hud, w: u32, h: u32) -> Vec<u32> {
    frame_at(city, hud, Playhead::Live, w, h)
}

fn frame_at(city: &City, hud: &Hud, playhead: Playhead, w: u32, h: u32) -> Vec<u32> {
    let mut px = vec![0u32; (w * h) as usize];
    let mut f = Frame::new(&mut px, w as usize, w, h).unwrap();
    render(city, city.t_ms, &mut f);
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    hud::paint(&mut fb, hud, &Stats::of(city), city, &slider(city, playhead), None, 0);
    px
}

#[test]
fn every_mode_paints_its_panels_over_the_city() {
    let mut city = replay(TERMINAL16).expect("the recorded log reads");
    for (n, suite) in [(1u8, "wire"), (2, "parser")] {
        let sealed = nonos_eventlog::TestSealed { digest: [n; 32], suite };
        city.apply_event(city.t_ms, &nonos_eventlog::Event::TestSealed(sealed));
    }
    let bare = {
        let mut px = vec![0u32; 1280 * 720];
        render(&city, city.t_ms, &mut Frame::new(&mut px, 1280, 1280, 720).unwrap());
        px
    };
    let mut seen = Vec::new();
    for (mode, legend, name) in [
        (Mode::Watch, false, "watch"),
        (Mode::Command, false, "command"),
        (Mode::Spectate, false, "spectate"),
        (Mode::Watch, true, "legend"),
    ] {
        let hud = Hud { mode, legend, picked: 3, ..Hud::new() };
        let px = frame(&city, &hud, 1280, 720);
        assert_ne!(px, bare, "{name}: the display drew nothing");
        assert!(!seen.contains(&px), "{name} looks like another mode");
        png::save(&format!("city_hud_{name}_1280x720"), &px, 1280);
        seen.push(px);
    }
}

#[test]
fn the_display_fits_the_smallest_window() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let hud = Hud { mode: Mode::Command, legend: true, ..Hud::new() };
    let px = frame(&city, &hud, 800, 600);
    png::save("city_hud_command_legend_800x600", &px, 800);
}

#[test]
fn the_slider_says_live_held_and_playing_and_the_lists_show() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let end = city.t_ms;
    let mut seen = Vec::new();
    for (playhead, name) in [
        (Playhead::Held { at: end / 3 }, "held"),
        (Playhead::Playing { from: end / 2, since: end, speed: 2 }, "playing"),
    ] {
        let px = frame_at(&city, &Hud::new(), playhead, 1280, 720);
        assert!(!seen.contains(&px));
        png::save(&format!("city_hud_slider_{name}_1280x720"), &px, 1280);
        seen.push(px);
    }
    let names = vec![String::from("3f2a91c0aa.nevl"), String::from("77e0b1d2bb.nevl")];
    let hud = Hud {
        recordings: Some((names, 1)),
        replaying: Some(String::from("77e0b1d2bb.nevl")),
        ..Hud::new()
    };
    let px = frame_at(&city, &hud, Playhead::Held { at: end / 4 }, 1280, 720);
    png::save("city_hud_recordings_1280x720", &px, 1280);
    assert!(!seen.contains(&px));
}
