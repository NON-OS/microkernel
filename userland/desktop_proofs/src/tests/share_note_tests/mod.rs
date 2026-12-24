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
//! A program at its share of the scene is refused a window and told so on
//! screen: once on reaching it, not on each window it asks for after, nor
//! on each move of a window it holds, and anew once it was under its share
//! again. A notice the shell did not take is tried again. The scene itself
//! refuses the window past the share and holds every window before it.

use crate::scene::{Layer, SceneTable, MAX_LAYERS_PER_OWNER};
use crate::scene_submit::submit_keyed_layer;
use crate::share_note::ShareNote;

const PID: u32 = 40;

fn window(handle: u64) -> Layer {
    Layer {
        owner_pid: PID,
        surface_handle: handle,
        x: (handle as u32 % 20) * 30,
        y: 40,
        width: 300,
        height: 200,
        z: 2,
        in_use: true,
        window_id: handle as u32,
        ..Layer::default()
    }
}

fn held(scene: &SceneTable) -> usize {
    scene.layers().filter(|l| l.owner_pid == PID).count()
}

/// The handler's path (server/handlers/scene_submit_layer.rs): told when
/// due and the shell took the notice; true when the window was placed.
fn ask(
    scene: &mut SceneTable,
    note: &mut ShareNote,
    l: Layer,
    shell_up: bool,
    said: &mut u32,
) -> bool {
    let before = held(scene);
    match submit_keyed_layer(scene, l, None) {
        Ok(_) => {
            note.placed(PID, before);
            true
        }
        Err(_) => {
            if note.due(PID, before) && shell_up {
                note.told(PID);
                *said += 1;
            }
            false
        }
    }
}

#[test]
fn a_program_past_its_share_is_told_once_and_not_on_each_window_after() {
    let (mut scene, mut note, mut said) = (SceneTable::new(), ShareNote::default(), 0);
    for h in 1..=MAX_LAYERS_PER_OWNER as u64 {
        assert!(ask(&mut scene, &mut note, window(h), true, &mut said), "window {h} placed");
    }
    assert_eq!(said, 0, "nothing said while there was room");
    for h in 17..=30 {
        assert!(!ask(&mut scene, &mut note, window(h), true, &mut said), "window {h} refused");
    }
    assert_eq!(said, 1, "told once, not on each window asked for after");
    assert_eq!(held(&scene), MAX_LAYERS_PER_OWNER, "the scene holds its share and no more");
    // A window it holds moved, at its share: no new telling.
    let moved = Layer { x: 500, ..window(3) };
    assert!(ask(&mut scene, &mut note, moved, true, &mut said), "the move is taken");
    assert!(!ask(&mut scene, &mut note, window(31), true, &mut said));
    assert_eq!(said, 1, "a move at its share does not make it told again");
    // One closed and one opened: under its share again, then at it.
    scene.drop_layer(PID, 2, 5);
    assert!(ask(&mut scene, &mut note, window(32), true, &mut said), "room for one more");
    assert!(!ask(&mut scene, &mut note, window(33), true, &mut said));
    assert_eq!(said, 2, "back at its share after it was under it, told anew");
}

#[test]
fn a_notice_the_shell_did_not_take_is_tried_again() {
    let (mut scene, mut note, mut said) = (SceneTable::new(), ShareNote::default(), 0);
    for h in 1..=MAX_LAYERS_PER_OWNER as u64 {
        ask(&mut scene, &mut note, window(h), true, &mut said);
    }
    assert!(!ask(&mut scene, &mut note, window(17), false, &mut said), "refused, shell down");
    assert_eq!(said, 0);
    assert!(!ask(&mut scene, &mut note, window(18), true, &mut said));
    assert_eq!(said, 1, "said once the shell is up");
}

#[test]
fn a_whole_scene_full_is_not_a_programs_share() {
    let note = ShareNote::default();
    assert!(!note.due(PID, MAX_LAYERS_PER_OWNER - 1), "room left in its share");
    assert!(!note.due(0, MAX_LAYERS_PER_OWNER), "no program");
    assert!(note.due(PID, MAX_LAYERS_PER_OWNER));
}

#[test]
fn the_toast_names_the_cap_and_the_program_whole() {
    let words = include_str!("../../../../compositor/src/server/share_say.rs");
    assert!(words.contains("\"{MAX_LAYERS_PER_OWNER} windows at most for \""));
    // The shell shows a toast's first TOAST_TEXT_MAX bytes under the
    // sender's name: "compositor: 16 windows at most for linux".
    let shown = format!("compositor: {MAX_LAYERS_PER_OWNER} windows at most for linux");
    assert!(shown.len() <= crate::toast_state::toast::TOAST_TEXT_MAX, "{shown}");
}
