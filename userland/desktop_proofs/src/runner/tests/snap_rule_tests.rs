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

//! Super and an arrow: the left and right halves of the work area meet with
//! no gap and no overlap, up is the green button, and down undoes the last
//! of them, out of full screen first, then out of a half to the rect the
//! window had before it. A window moved by hand since has nothing to go
//! back to.

use super::super::snap_rule::{edge, half, Side, Snap, SnapState, EDGE_PX};

const WORK: (u32, u32, u32, u32) = (0, 28, 1920, 1052);
const OWN: (u32, u32, u32, u32) = (200, 140, 900, 600);

#[test]
fn the_halves_meet_and_fill_the_work_area() {
    for work in [WORK, (0, 56, 3840, 2104), (10, 28, 1281, 691)] {
        let (l, r) = (half(Side::Left, work), half(Side::Right, work));
        assert_eq!((l.0, l.1, l.3), (work.0, work.1, work.3));
        assert_eq!((r.1, r.3), (work.1, work.3));
        assert_eq!(l.0 + l.2, r.0, "no gap and no overlap at {work:?}");
        assert_eq!(l.2 + r.2, work.2, "the odd pixel is the right half's");
    }
}

#[test]
fn left_then_back_returns_the_window_to_its_own_rect() {
    let mut s = SnapState::new();
    let left = half(Side::Left, WORK);
    assert_eq!(s.step(Side::Left, OWN, OWN, false, WORK), Snap::Place(left));
    assert_eq!(s.step(Side::Back, left, OWN, false, WORK), Snap::Place(OWN));
    assert_eq!(s.step(Side::Back, OWN, OWN, false, WORK), Snap::Stay, "once only");
}

#[test]
fn left_then_right_still_goes_back_to_the_rect_before_the_first() {
    let mut s = SnapState::new();
    let (left, right) = (half(Side::Left, WORK), half(Side::Right, WORK));
    s.step(Side::Left, OWN, OWN, false, WORK);
    assert_eq!(s.step(Side::Right, left, OWN, false, WORK), Snap::Place(right));
    assert_eq!(s.step(Side::Right, right, OWN, false, WORK), Snap::Stay, "already there");
    assert_eq!(s.step(Side::Back, right, OWN, false, WORK), Snap::Place(OWN));
}

#[test]
fn up_is_the_green_button_and_down_leaves_full_screen_first() {
    let mut s = SnapState::new();
    let left = half(Side::Left, WORK);
    s.step(Side::Left, OWN, OWN, false, WORK);
    assert_eq!(s.step(Side::Full, left, OWN, false, WORK), Snap::Toggle);
    let full = (0, 28, 1920, 1052);
    assert_eq!(s.step(Side::Full, full, left, true, WORK), Snap::Stay, "full already");
    assert_eq!(s.step(Side::Back, full, left, true, WORK), Snap::Toggle, "out of full screen");
    assert_eq!(
        s.step(Side::Back, left, left, false, WORK),
        Snap::Place(OWN),
        "then out of the half"
    );
}

#[test]
fn a_half_from_full_screen_keeps_the_rect_out_of_it() {
    let mut s = SnapState::new();
    let full = (0, 28, 1920, 1052);
    let right = half(Side::Right, WORK);
    assert_eq!(s.step(Side::Right, full, OWN, true, WORK), Snap::Place(right));
    assert_eq!(s.step(Side::Back, right, right, false, WORK), Snap::Place(OWN));
}

#[test]
fn a_window_moved_by_hand_since_its_half_stays_where_it_was_put() {
    let mut s = SnapState::new();
    s.step(Side::Left, OWN, OWN, false, WORK);
    let moved = (300, 200, 960, 1052);
    assert_eq!(s.step(Side::Back, moved, moved, false, WORK), Snap::Stay);
    assert_eq!(s.step(Side::Back, OWN, OWN, false, WORK), Snap::Stay);
    assert_eq!(s.step(Side::Back, OWN, OWN, false, WORK), Snap::Stay, "nothing kept");
}

#[test]
fn a_new_run_of_halves_keeps_the_rect_the_window_has_then() {
    let mut s = SnapState::new();
    s.step(Side::Left, OWN, OWN, false, WORK);
    let moved = (300, 200, 700, 500);
    let right = half(Side::Right, WORK);
    assert_eq!(s.step(Side::Right, moved, moved, false, WORK), Snap::Place(right));
    assert_eq!(s.step(Side::Back, right, right, false, WORK), Snap::Place(moved));
}

#[test]
fn the_side_word_reads_back_and_nothing_else_reads() {
    for side in [Side::Left, Side::Right, Side::Full, Side::Back] {
        assert_eq!(Side::of(side.word()), Some(side));
    }
    assert_eq!(Side::of(0), None);
    assert_eq!(Side::of(5), None);
}

#[test]
fn a_pointer_at_an_edge_names_that_side_and_none_inside() {
    let (d, top) = ((1920, 1080), 28);
    assert_eq!(edge((0, 500), d, top), Some(Side::Left));
    assert_eq!(edge((EDGE_PX - 1, 500), d, top), Some(Side::Left));
    assert_eq!(edge((EDGE_PX, 500), d, top), None);
    assert_eq!(edge((1919, 500), d, top), Some(Side::Right));
    assert_eq!(edge((1920 - EDGE_PX - 1, 500), d, top), None);
    assert_eq!(edge((960, 27), d, top), Some(Side::Full));
    assert_eq!(edge((0, 0), d, top), Some(Side::Full), "the corner is the top");
    assert_eq!(edge((960, 28), d, top), None);
    assert_eq!(edge((960, 1079), d, top), None, "the foot is no side");
}
