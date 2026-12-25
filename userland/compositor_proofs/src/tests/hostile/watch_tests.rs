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

//! What the compositor sees a window do (state/scene/watch.rs): the size it
//! asked for kept beside the size it got, an undrawn window timed from when
//! it was first looked at, and its notes changed only by what it does.

use crate::scene::watch::{huge, BLANK_MS, EDGE_SLACK};
use crate::scene::{Watch, BLANK, FLOOD, HUGE};
use crate::scene_submit::{submit_keyed_layer, submit_layer};

use super::rig::Desk;

const W: u32 = 320;
const H: u32 = 200;

#[test]
fn a_size_past_the_screen_by_more_than_the_edge_is_huge_and_one_at_the_edge_is_not() {
    let c = (1920, 1080);
    assert!(!huge((1920, 1080), c), "a maximised window");
    assert!(!huge((1920 + EDGE_SLACK, 1080 + EDGE_SLACK), c), "an edge apart from the WM's size");
    assert!(huge((1920 + EDGE_SLACK + 1, 10), c));
    assert!(huge((10, 1080 + EDGE_SLACK + 1), c));
    assert!(huge((u32::MAX, u32::MAX), c));
    assert!(huge((u32::MAX, u32::MAX), (u32::MAX - 1, u32::MAX - 1)) == false, "no overflow");
}

#[test]
fn a_huge_window_is_cut_to_the_screen_and_keeps_the_size_it_asked_for() {
    let mut d = Desk::new(W, H);
    let h = d.window(7, 1, (0, 0), (40_000, 30_000), 0xFF20_4060);
    let l = d.layer(h);
    assert_eq!((l.width, l.height), (W, H), "cut to the canvas");
    assert_eq!(l.watch.asked, (40_000, 30_000));
    assert_eq!(d.look(5, |_| false).len(), 1, "its notes changed: repainted once");
    assert_eq!(d.layer(h).watch.notes, HUGE);
    assert!(d.look(6, |_| false).is_empty(), "the same notes repaint nothing");
    // Placed at the far corner it is cut from there, and still huge.
    let h2 = d.window(8, 1, (W - 10, H - 10), (u32::MAX, u32::MAX), 0xFF00_0000);
    let l2 = d.layer(h2);
    assert_eq!((l2.width, l2.height), (10, 10));
    d.look(7, |_| false);
    assert_eq!(d.layer(h2).watch.notes & HUGE, HUGE);
}

#[test]
fn a_window_that_never_draws_is_blank_only_after_blank_ms_from_when_it_was_first_seen() {
    let mut d = Desk::new(W, H);
    let h = d.window(7, 1, (10, 10), (100, 80), 0);
    let t0 = 50_000;
    assert!(d.look(t0, |_| false).is_empty(), "stamped, nothing to say yet");
    assert_eq!(d.layer(h).watch.since, t0);
    assert!(d.look(t0 + BLANK_MS - 1, |_| false).is_empty());
    assert_eq!(d.look(t0 + BLANK_MS, |_| false).len(), 1);
    assert_eq!(d.layer(h).watch.notes, BLANK);
    // It draws at last: the panel goes, at once.
    d.scene.set_opaque(7, h, false);
    assert_eq!(d.look(t0 + BLANK_MS + 1, |_| false).len(), 1);
    assert_eq!(d.layer(h).watch.notes, 0);
}

#[test]
fn a_commit_a_present_and_content_each_count_as_drawing() {
    for way in 0..3 {
        let mut d = Desk::new(W, H);
        let h = d.window(7, 1, (0, 0), (50, 50), 0);
        match way {
            0 => d.scene.drew(7, |_| true, |_| false),
            1 => {
                d.scene.set_opaque(7, h, true);
            }
            _ => {
                let c = crate::scene::Content { handle: 99, ..Default::default() };
                d.scene.set_content(7, h, c).expect("its layer");
            }
        }
        assert!(d.layer(h).watch.drawn, "way {way}");
        d.look(1, |_| false);
        assert!(d.look(1 + BLANK_MS * 10, |_| false).is_empty(), "way {way}: never blank");
    }
    // Content taken away is not a drawing.
    let mut d = Desk::new(W, H);
    let h = d.window(7, 1, (0, 0), (50, 50), 0);
    d.scene.set_content(7, h, Default::default()).expect("its layer");
    assert!(!d.layer(h).watch.drawn);
}

#[test]
fn a_move_keeps_what_the_window_drew_and_a_new_buffer_is_watched_from_the_start() {
    let mut d = Desk::new(W, H);
    let h = d.window(7, 1, (0, 0), (60, 40), 0xFF11_2233);
    d.scene.set_opaque(7, h, true);
    d.look(10, |_| false);
    d.place(7, 1, h, (30, 20), (60, 40));
    let moved = d.layer(h);
    assert!(moved.watch.drawn && moved.x == 30, "a move keeps it drawn");
    // A resize to another surface: that one has drawn nothing yet.
    let new = h + 1;
    d.kernel.register(new, 90, 50, |_, _| 0);
    let placed = crate::requests::place::Placed {
        handle: new,
        x: 30,
        y: 20,
        width: 90,
        height: 50,
        z: 1,
        curtain: false,
    };
    let l = placed.layer(7, W, H).expect("on");
    let l = crate::scene::Layer { window_id: 1, ..l };
    submit_keyed_layer(&mut d.scene, l, Some(h)).expect("replaced");
    let now = d.layer(new);
    assert_eq!(now.watch, Watch { asked: (90, 50), ..Watch::default() });
    d.look(20, |_| false);
    d.look(20 + BLANK_MS, |_| false);
    assert_eq!(d.layer(new).watch.notes, BLANK);
}

#[test]
fn the_desktops_own_layers_are_never_told_of() {
    let mut d = Desk::new(W, H);
    // The shell's chrome: submitted the old way, the whole screen, never
    // drawn in this proof, asked bigger than the canvas.
    let mut l = crate::requests::place::Placed {
        handle: 5,
        x: 0,
        y: 0,
        width: W * 4,
        height: H * 4,
        z: 3,
        curtain: false,
    }
    .layer(2, W, H)
    .expect("on");
    l.surface_handle = 5;
    submit_layer(&mut d.scene, l).expect("room");
    for now in [1, BLANK_MS * 2, BLANK_MS * 9] {
        assert!(d.look(now, |_| true).is_empty());
    }
    assert_eq!(d.layer(5).watch.notes, 0);
}

#[test]
fn every_note_is_shown_together_and_each_goes_on_its_own() {
    let mut d = Desk::new(W, H);
    let h = d.window(7, 1, (0, 0), (W * 9, H * 9), 0);
    d.look(1, |_| true);
    d.look(1 + BLANK_MS, |_| true);
    assert_eq!(d.layer(h).watch.notes, HUGE | BLANK | FLOOD);
    d.look(2 + BLANK_MS, |_| false);
    assert_eq!(d.layer(h).watch.notes, HUGE | BLANK);
    d.place(7, 1, h, (0, 0), (W, H));
    d.look(3 + BLANK_MS, |_| false);
    assert_eq!(d.layer(h).watch.notes, BLANK, "a size that fits is not huge");
}
