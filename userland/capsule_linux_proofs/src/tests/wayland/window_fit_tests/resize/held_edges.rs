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

//! Where a resized window is placed: from the edge a resize held when the
//! client draws another size, with its configure only, never wrapping.

use super::{at, held, FRAME, SCREEN, TOP};
use crate::fit::{sized, Fit, Held, Mode, Sides};

/// A left edge dragged 50 to the left: the guest is told 450 wide at x 50,
/// its right edge where it was, at 524.
fn left_told(fit: &mut Fit, serial: u32) -> Held {
    let r = held(Sides { left: true, ..Sides::default() });
    let rect = sized(&r, at(-50, 0), FRAME, TOP, SCREEN);
    assert_eq!(rect, (50, 80, 450, 300));
    let h = Held::of(&r, rect, FRAME, TOP);
    assert_eq!(h, Held { right: Some(524), bottom: None, top: TOP });
    fit.resize(rect, h, serial).expect("in its own size");
    h
}

#[test]
fn a_client_that_draws_another_width_keeps_the_right_edge_a_left_resize_held() {
    let mut fit = Fit::default();
    left_told(&mut fit, 7);
    fit.ack(7);
    // It keeps whole cells, 440 wide, frame and all 464: placed from the
    // right edge at 524, not at the told x of 50.
    assert_eq!(fit.corner(Some((100, 80)), 464, 340), (60, 80));
    // Drawn as told: at the told corner.
    assert_eq!(fit.corner(Some((100, 80)), 474, 340), (50, 80));
    fit.shown();
    assert_eq!(fit.corner(Some((60, 80)), 464, 340), (60, 80), "nothing due: where it is");
}

#[test]
fn a_top_resize_keeps_the_bottom_and_never_goes_above_the_menubar() {
    let mut fit = Fit::default();
    let r = held(Sides { top: true, ..Sides::default() });
    let rect = sized(&r, at(0, -20), FRAME, TOP, SCREEN);
    assert_eq!(rect, (100, 60, 400, 320));
    let h = Held::of(&r, rect, FRAME, TOP);
    assert_eq!(h.bottom, Some(420));
    fit.resize(rect, h, 5).expect("in its own size");
    fit.ack(5);
    assert_eq!(fit.corner(None, 424, 350), (100, 70), "a shorter one: its bottom kept");
    assert_eq!(fit.corner(None, 424, 1000), (100, TOP), "a taller one: below the menubar");
}

#[test]
fn a_right_or_bottom_resize_holds_nothing_and_goes_to_the_told_corner() {
    let r = held(Sides { right: true, bottom: true, ..Sides::default() });
    let rect = sized(&r, at(50, 30), FRAME, TOP, SCREEN);
    let h = Held::of(&r, rect, FRAME, TOP);
    assert_eq!((h.right, h.bottom), (None, None));
    let mut fit = Fit::default();
    fit.resize(rect, h, 3).expect("in its own size");
    fit.ack(3);
    assert_eq!(fit.corner(None, 300, 200), (100, 80));
}

#[test]
fn what_a_resize_held_goes_with_its_configure_and_not_with_the_next() {
    let mut fit = Fit::default();
    left_told(&mut fit, 7);
    // Maximised before the guest acked the resize: the maximise is due, and
    // its corner is its own.
    let fill = (0, 30, 1920, 1050);
    let s = fit.ask(Mode::Maximized, Some((50, 80, 450, 300)), fill, 8).expect("max").serial;
    fit.ack(7);
    assert_eq!(fit.due(), None, "the resize was replaced");
    fit.ack(s);
    assert_eq!(fit.corner(Some((100, 80)), 1920, 1050), (0, 30));
    // Told again under a new serial, a resize keeps what it held.
    let mut fit = Fit::default();
    left_told(&mut fit, 7);
    let _ = fit.again(9);
    fit.ack(9);
    assert_eq!(fit.corner(Some((100, 80)), 464, 340), (60, 80));
}

#[test]
fn held_edges_saturate_rather_than_wrap() {
    let h = Held { right: Some(10), bottom: Some(5), top: 0 };
    assert_eq!(h.corner((3, 3), (u32::MAX, u32::MAX)), (0, 0));
    let r = held(Sides { left: true, top: true, ..Sides::default() });
    let far = Held::of(&r, (u32::MAX, u32::MAX, 9, 9), FRAME, TOP);
    assert_eq!((far.right, far.bottom), (Some(u32::MAX), Some(u32::MAX)));
}
