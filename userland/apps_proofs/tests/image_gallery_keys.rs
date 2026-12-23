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
//! The gallery from the keyboard and the wheel: the arrows move the
//! selection one tile or one row and stop at the first and last image, the
//! wheel scrolls a row and stops at both ends, the view follows a selection
//! onto the row just past it, and a swipe as steep as it is wide steps nothing.

use apps_proofs::viewer::gallery::input::{on_event, GalleryAction};
use apps_proofs::viewer::gallery::layout::{follow, full_rows, grid, max_scroll};
use apps_proofs::viewer::gallery::state::{Entry, GalleryState};
use apps_proofs::viewer::nav::swipe_delta;
use nonos_app_skeleton::input::{KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_UP};
use nonos_app_skeleton::{InputEvent, InputKind};

const W: u32 = 720;
const H: u32 = 520;

fn gallery(n: usize) -> GalleryState {
    let mut g = GalleryState::new();
    g.entries = (0..n)
        .map(|i| Entry { path: format!("/p/{i}.png"), thumb: None, tw: 0, th: 0, failed: false })
        .collect();
    g
}

fn ev(kind: InputKind, code: u32, delta_y: i32) -> InputEvent {
    InputEvent { kind, flags: 0, code, x: 0, y: 0, delta_x: 0, delta_y, timestamp_ns: 0 }
}

fn press(g: &mut GalleryState, code: u32) -> usize {
    on_event(g, &ev(InputKind::KeyDown, code, 0), W, H);
    g.sel
}

#[test]
fn the_arrows_move_a_tile_or_a_row_and_stop_at_the_ends() {
    let cols = grid(W).cols as usize;
    let mut g = gallery(cols * 3 + 1);
    let last = g.entries.len() - 1;
    assert_eq!(press(&mut g, KEY_LEFT), 0, "nothing before the first");
    assert_eq!(press(&mut g, KEY_RIGHT), 1);
    assert_eq!(press(&mut g, KEY_DOWN), 1 + cols);
    assert_eq!(press(&mut g, KEY_UP), 1);
    g.sel = last;
    assert_eq!(press(&mut g, KEY_RIGHT), last, "nothing after the last");
    g.sel = last - 1;
    assert_eq!(press(&mut g, KEY_DOWN), last, "a row down past the end lands on the last");
    assert!(matches!(
        on_event(&mut gallery(0), &ev(InputKind::KeyDown, KEY_RIGHT, 0), W, H),
        GalleryAction::None
    ));
}

#[test]
fn the_wheel_scrolls_a_row_and_stops_at_both_ends() {
    let mut g = gallery(200);
    let max = max_scroll(200, H, &grid(W));
    let wheel = |g: &mut GalleryState, d| {
        on_event(g, &ev(InputKind::Wheel, 0, d), W, H);
        g.scroll
    };
    assert_eq!(wheel(&mut g, 1), 0, "up at the top stays");
    assert_eq!(wheel(&mut g, -1), 1, "down one row");
    g.scroll = max;
    assert_eq!(wheel(&mut g, -1), max, "down at the bottom stays");
}

#[test]
fn the_view_follows_a_selection_onto_the_row_just_past_it() {
    let gr = grid(W);
    let (cols, shown) = (gr.cols as usize, full_rows(H, &gr));
    let sel = shown * cols;
    assert_eq!(follow(0, sel, 200, H, &gr), 1, "the first row past the view scrolls it one");
    assert_eq!(follow(0, sel - 1, 200, H, &gr), 0, "the last row in view does not");
}

#[test]
fn a_swipe_as_steep_as_it_is_wide_steps_nothing() {
    assert_eq!(swipe_delta(300, 300, false), None);
    assert_eq!(swipe_delta(300, 299, false), Some(-1));
}
