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
//! Street: E goes in from any mode and back out to Watch, Tab goes to the
//! next agent only there; the feet walk while a key is held, at the same
//! pace whatever the ticks, turn, stop when let go, and stand behind an
//! agent on Tab; and the street drawn with its display over it.

use city_proofs::{replay, TERMINAL16};
use nonos_app_skeleton::{PaintBuffer, KEY_TAB, KEY_UP};
use nonos_city::recorder::Playhead;
use nonos_city::street::render_street;
use nonos_city::street::stride::start;
use nonos_city::street::trig::TURN;
use nonos_city::street::where_is;
use nonos_city::{Frame, Stats};

use super::city::feet::{Feet, PACE};
use super::city::hud::{self, Hud};
use super::city::mode::{on_key, Action, Mode};
use super::png;
use super::shots::slider;

#[test]
fn e_goes_into_the_street_and_back_and_tab_is_the_streets() {
    for mode in [Mode::Watch, Mode::Command, Mode::Spectate] {
        assert_eq!(on_key(mode, 'e' as u32), Action::Switch(Mode::Street));
        assert_eq!(on_key(mode, KEY_TAB), Action::Nothing);
    }
    assert_eq!(on_key(Mode::Street, 'E' as u32), Action::Switch(Mode::Watch));
    assert_eq!(on_key(Mode::Street, KEY_TAB), Action::NextAgent);
}

#[test]
fn the_feet_walk_while_a_key_is_held_at_one_pace() {
    let city = replay(TERMINAL16);
    let (mut fine, mut coarse) = (Feet::new(), Feet::new());
    assert!(fine.key(KEY_UP, true) && coarse.key('W' as u32, true));
    assert!(!fine.key('q' as u32, true), "not a walking key");
    for t in (0..=1000).step_by(16) {
        fine.tick(&city, t);
    }
    for t in (0..=1000).step_by(50) {
        coarse.tick(&city, t);
    }
    let gone = |f: &Feet| start().at.z - f.walker.at.z;
    assert!((gone(&fine) - PACE).abs() < PACE / 20, "a second north: {}", gone(&fine));
    assert!((gone(&fine) - gone(&coarse)).abs() < PACE / 20, "the same pace at any tick rate");
    assert!(fine.walker.moving);
    fine.key(KEY_UP, false);
    let here = fine.walker.at;
    fine.tick(&city, 1100);
    assert_eq!((fine.walker.at, fine.walker.moving), (here, false));
    fine.key('a' as u32, true);
    fine.tick(&city, 1200);
    assert!(fine.walker.yaw > TURN / 2, "turning left raises the heading");
    fine.key(KEY_UP, true);
    fine.release();
    let still = fine.walker;
    fine.tick(&city, 1300);
    fine.tick(&city, 1400);
    assert_eq!((fine.walker.at, fine.walker.yaw), (still.at, still.yaw), "let go of every key");
}

#[test]
fn tab_puts_the_owner_just_behind_an_agent_facing_its_way() {
    let city = replay(TERMINAL16);
    let mut feet = Feet::new();
    feet.beside(&city, 3, city.t_ms);
    let (at, yaw, _) = where_is(&city, &city.agents[3], city.t_ms);
    assert_eq!(feet.walker.yaw, yaw);
    let d = (feet.walker.at.x - at.x).abs() + (feet.walker.at.z - at.z).abs();
    assert!(d > 0 && d <= 520, "just behind: {d}");
}

#[test]
fn the_street_with_its_display_over_it() {
    let city = replay(TERMINAL16);
    let (w, h) = (1280u32, 720u32);
    let mut feet = Feet::new();
    feet.beside(&city, 5, city.t_ms);
    let mut px = vec![0u32; (w * h) as usize];
    let mut depth = vec![0u32; px.len()];
    let mut f = Frame::new(&mut px, w as usize, w, h).expect("a frame");
    render_street(&city, city.t_ms, &feet.walker, &mut f, &mut depth);
    let bare = px.clone();
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    let hud = Hud { mode: Mode::Street, picked: 5, ..Hud::new() };
    hud::paint(&mut fb, &hud, &Stats::of(&city), &city, &slider(&city, Playhead::Live), None);
    assert_ne!(px, bare);
    png::save("city_hud_street_1280x720", &px, w);
}
