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
//! next agent only there and H, Y and N work there as in Command; the feet
//! walk while a key is held, at one pace whatever the ticks, stop when let
//! go, keep Up, Down, W and S from switching modes, and stand behind an
//! agent; and the street drawn with its tags, map and display over it.

use city_proofs::{replay, TERMINAL16};
use city_scene::street::lay;
use city_scene::Owner;
use nonos_app_skeleton::{PaintBuffer, KEY_LEFT, KEY_RIGHT, KEY_TAB, KEY_UP};
use nonos_city::recorder::Playhead;
use nonos_city::Stats;

use super::city::feet::{Feet, BEHIND, PACE};
use super::city::hud::{self, Hud};
use super::city::mode::{on_key, Action, Mode};
use super::png;
use super::shots::slider;

#[test]
fn e_goes_into_the_street_and_back_and_tab_and_the_hand_work_there() {
    for mode in [Mode::Watch, Mode::Command, Mode::Spectate] {
        assert_eq!(on_key(mode, 'e' as u32), Action::Switch(Mode::Street));
        assert_eq!(on_key(mode, KEY_TAB), Action::Nothing);
    }
    assert_eq!(on_key(Mode::Street, 'E' as u32), Action::Switch(Mode::Watch));
    assert_eq!(on_key(Mode::Street, KEY_TAB), Action::NextAgent);
    assert_eq!(on_key(Mode::Street, 'h' as u32), Action::Toggle);
    assert_eq!(on_key(Mode::Street, 'Y' as u32), Action::Approve(true));
    assert_eq!(on_key(Mode::Street, 'n' as u32), Action::Approve(false));
}

#[test]
fn the_feet_walk_while_a_key_is_held_at_one_pace() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let street = lay(&city, &[60; 7], &[0, 1, 2, 3, 4, 5, 6]);
    let (mut fine, mut coarse) = (Feet::new(), Feet::new());
    assert!(fine.key(KEY_RIGHT, true) && coarse.key(KEY_RIGHT, true));
    assert!(fine.key(KEY_UP, true) && fine.key('w' as u32, true), "held, so no mode switches");
    assert!(!fine.key('q' as u32, true));
    (0..1000).step_by(16).chain([1000]).for_each(|t| fine.tick(&street, t));
    (0..=1000).step_by(50).for_each(|t| coarse.tick(&street, t));
    let gone = |f: &Feet| f.owner.at() - Owner::new().at();
    assert_eq!(gone(&fine), PACE, "a second east");
    assert_eq!(gone(&fine), gone(&coarse), "one pace at any tick rate");
    fine.release();
    let here = fine.owner.at();
    (1100..1500).step_by(16).for_each(|t| fine.tick(&street, t));
    assert_eq!((fine.owner.at(), fine.owner.moving), (here, false));
}

#[test]
fn tab_puts_the_owner_just_behind_an_agent_facing_its_way() {
    let mut feet = Feet::new();
    let f = city_scene::Figure { x: 900, west: true, running: false, agent: 3 };
    feet.beside(&f);
    assert_eq!((feet.owner.at(), feet.owner.west), (900 + BEHIND, true));
}

#[test]
fn the_street_with_its_tags_map_and_display_over_it() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let i = (0..city.agents.len()).max_by_key(|&i| city.agents[i].moved_ms).expect("agents");
    let now = city.agents[i].moved_ms + 300;
    let (_, scene) = super::scene_shot(&city, now, &Owner::new());
    let mut feet = Feet::new();
    feet.beside(&scene.figures[i]);
    let (mut px, scene) = super::scene_shot(&city, now, &feet.owner);
    let marks = super::marks_on_screen(&scene);
    assert!(marks.iter().any(|&(_, _, a)| a == i), "the agent ahead is marked");
    let (w, h) = (1280u32, 720u32);
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    let bare = fb.pixels.to_vec();
    hud::paint_tags(&mut fb, &city, &marks, i);
    assert_ne!(fb.pixels.to_vec(), bare, "its tag is painted");
    let hud = Hud { mode: Mode::Street, picked: i, near: true, ..Hud::new() };
    hud::paint(&mut fb, &hud, &Stats::of(&city), &city, &slider(&city, Playhead::Live), None, 0);
    let before = fb.pixels.to_vec();
    hud::paint_map(&mut fb, &city, &scene, &feet.owner, i);
    assert_ne!(fb.pixels.to_vec(), before, "the map is painted");
    png::save("city_hud_street_1280x720", &px, w);
}

/// The key line names A for the Agora and D for the look in every mode, so
/// on foot they reach their actions and only the arrows walk.
#[test]
fn a_and_d_keep_their_actions_on_foot() {
    let mut feet = Feet::new();
    for c in ['a', 'A', 'd', 'D'] {
        assert!(!feet.key(c as u32, true), "{c} is not a walking key");
    }
    assert_eq!(on_key(Mode::Street, 'a' as u32), Action::Agora);
    assert_eq!(on_key(Mode::Street, 'd' as u32), Action::Look);
    assert!(feet.key(KEY_LEFT, true), "Left walks west");
}
