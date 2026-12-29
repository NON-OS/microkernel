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

//! Where a window that may take a half opens, on every screen size the
//! desktop runs at and on two displays: never under the menubar, never past
//! an edge or over the dock, and the visible edge of each window, its frame
//! inside the shadow, one gap from each edge and from its neighbour, to the
//! pixel. The first window takes the right half, the next the left, and
//! with both taken there is no half left for a third.

use super::cascade_band_tests::dock_for;
use super::constants::menubar_for;
use super::constants::scale_rule::quarters_for as quarters;
use super::halves::{at, half, Area, Half, GAP, NARROW_W, SHADOW};
use super::open_rule::free_half;

const SCREENS: [(u32, u32); 5] =
    [(1024, 768), (1366, 768), (1920, 1080), (2560, 1440), (3840, 2160)];

/// The work area as the window manager hands it to the rule.
fn work(x: u32, w: u32, h: u32, band: u32) -> Area {
    let bar = menubar_for(w, h);
    (x, bar, w, h - bar - band)
}

/// The visible frame of a window rect: the shadow taken off each side.
fn frame((x, y, w, h): Area, q: u32) -> Area {
    let m = at(SHADOW, q);
    (x + m, y + m, w - 2 * m, h - 2 * m)
}

/// Every edge of `r` inside the work area `area`: below the menubar, above
/// the band, inside both sides; and its frame one gap from the area's top
/// and foot, and from its left and right side where `sides` says.
fn holds(r: Area, area: Area, q: u32, sides: (bool, bool), what: &str) {
    let (wx, wy, ww, wh) = area;
    let g = at(GAP, q);
    assert!(r.1 >= wy, "{what}: under the menubar");
    assert!(r.0 >= wx && r.0 + r.2 <= wx + ww, "{what}: past a side edge");
    assert!(r.1 + r.3 <= wy + wh, "{what}: past the foot of the work area");
    let f = frame(r, q);
    assert_eq!(f.1 - wy, g, "{what}: top gap");
    assert_eq!(wy + wh - (f.1 + f.3), g, "{what}: foot gap");
    if sides.0 {
        assert_eq!(f.0 - wx, g, "{what}: left gap");
    }
    if sides.1 {
        assert_eq!(wx + ww - (f.0 + f.2), g, "{what}: right gap");
    }
}

#[test]
fn the_first_takes_the_right_half_and_the_next_the_left() {
    for (w, h) in SCREENS {
        for band in [0, dock_for(w, h)] {
            let (q, a) = (quarters(w, h), work(0, w, h, band));
            let what = format!("{w}x{h} band {band}");
            let first = free_half(&[a], q, &[]).expect("an empty screen has a half");
            assert_eq!(first, half(Half::Right, a, q));
            if w < NARROW_W {
                holds(first, a, q, (true, true), &format!("{what} whole width"));
                assert_eq!(free_half(&[a], q, &[first]), None, "{what}: one window fills it");
                continue;
            }
            holds(first, a, q, (false, true), &format!("{what} right"));
            let second = free_half(&[a], q, &[first]).expect("the left half is free");
            assert_eq!(second, half(Half::Left, a, q));
            holds(second, a, q, (true, false), &format!("{what} left"));
            let between = frame(first, q).0 - (frame(second, q).0 + frame(second, q).2);
            assert_eq!(between, at(GAP, q), "{what}: gap between the halves");
            assert_eq!(second.1, first.1, "{what}: the halves share a top");
            assert_eq!(second.3, first.3, "{what}: the halves share a height");
            assert!(first.2 - second.2 <= 1, "{what}: halves differ by the odd pixel at most");
            assert_eq!(free_half(&[a], q, &[first, second]), None, "{what}: both taken");
        }
    }
}

#[test]
fn two_displays_fill_the_first_then_the_second() {
    let (lw, lh, rw, rh) = (1920, 1080, 2560, 1440);
    let q = quarters(lw + rw, rh);
    let works = [work(0, lw, lh, 0), work(lw, rw, rh, 0)];
    let mut showing = Vec::new();
    let want = [(Half::Right, 0), (Half::Left, 0), (Half::Right, 1), (Half::Left, 1)];
    for (i, (side, on)) in want.into_iter().enumerate() {
        let got = free_half(&works, q, &showing).expect("a half is free");
        assert_eq!(got, half(side, works[on], q), "window {i}");
        let sides = (side == Half::Left, side == Half::Right);
        holds(got, works[on], q, sides, &format!("window {i} on display {on}"));
        showing.push(got);
    }
    assert_eq!(free_half(&works, q, &showing), None, "every half taken");
}

#[test]
fn a_half_is_taken_while_a_window_covers_its_middle() {
    let (w, h) = (1920, 1080);
    let (q, a) = (quarters(w, h), work(0, w, h, 0));
    // A window centred at its own size covers the middle of both halves.
    let centred = (360, 200, 1200, 700);
    assert_eq!(free_half(&[a], q, &[centred]), None);
    // A small window in the left half leaves the right one free.
    let small = (100, 300, 300, 200);
    assert_eq!(free_half(&[a], q, &[small]), Some(half(Half::Right, a, q)));
    // A window off the middle of the right half leaves it free.
    let corner = (w - 200, 600, 200, 200);
    assert_eq!(free_half(&[a], q, &[corner]), Some(half(Half::Right, a, q)));
}
