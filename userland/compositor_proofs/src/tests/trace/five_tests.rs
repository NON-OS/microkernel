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

//! The five-window desk of the harness (bench/five.rs) is the desk it says:
//! composed, each window shows where it is and the front one over the rest;
//! a raised window shows over the one that was in front; and every scene
//! runs its frames with the screen it composed copied out whole.

use crate::bench::clock::Clock;
use crate::bench::five::{desk, step, window, Kind, WINDOWS};

const W: u32 = 640;
const H: u32 = 360;

/// The pixel the screen shows at (x, y).
fn at(d: &crate::bench::desk::Desk, x: u32, y: u32) -> u32 {
    d.scanout[(y * W + x) as usize]
}

#[test]
fn the_front_window_is_over_the_rest_and_a_raised_one_over_it() {
    let clock = Clock::new();
    let mut d = desk(W, H);
    d.frame(&clock);
    let front = window(W, H, WINDOWS - 1);
    let back = window(W, H, 0);
    // A point of the back window no window over it covers.
    let (bx, by) = (back.x + 4, back.y + 4);
    let (fx, fy) = (front.x + front.width / 2, front.y + front.height / 2);
    let back_px = at(&d, bx, by);
    let front_px = at(&d, fx, fy);
    assert_ne!(back_px, front_px);
    assert_eq!(front_px >> 16 & 0xFF, 0x30 * (WINDOWS - 1), "the front window is on top");
    // The back window raised: its pixels show where the front one's were.
    step(&mut d, Kind::Raise, 0);
    d.frame(&clock);
    let (x, y) = (front.x + 4, front.y + 4);
    assert!(x < back.x + back.width && y < back.y + back.height);
    assert_eq!(at(&d, x, y) >> 16 & 0xFF, 0, "the raised window is over the one in front");
}

#[test]
fn every_scene_composes_its_frames() {
    let clock = Clock::new();
    for kind in Kind::ALL {
        let mut d = desk(W, H);
        d.frame(&clock);
        for i in 0..12 {
            step(&mut d, kind, i);
            let rec = d.frame(&clock);
            assert!(rec.end >= rec.start, "{}", kind.name());
        }
        assert_eq!(d.scanout, d.canvas, "{}: the screen shows what was composed", kind.name());
    }
}
