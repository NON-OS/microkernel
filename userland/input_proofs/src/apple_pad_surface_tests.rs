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

//! The range of an Apple trackpad as its reply gives it, and where a
//! finger is in it.

use super::apple_pad_wire::{pad, range, report, tip};
use nonos_hid_decode::apple_pad::{Report, Surface};

#[test]
fn the_range_is_the_one_the_pad_gives_and_a_senseless_one_is_refused() {
    assert_eq!(pad().span(), (4000, 2000));
    let widest = range((i16::MIN, i16::MIN), (i16::MAX, i16::MAX));
    assert_eq!(Surface::parse(&widest).map(|s| s.span()), Some((65535, 65535)));
    let good = range((0, 0), (10, 10));
    (0..17).for_each(|len| assert_eq!(Surface::parse(&good[..len]), None));
    let mut other = good.clone();
    other[0] = 0x75;
    assert_eq!(Surface::parse(&other), None);
    for (min, max) in [((5, 0), (5, 9)), ((0, 5), (9, 5)), ((9, 0), (0, 9)), ((0, 9), (9, 0))] {
        assert_eq!(Surface::parse(&range(min, max)), None);
    }
}

#[test]
fn a_place_counts_from_the_far_left_corner_and_stops_at_the_edges() {
    let at = |x, y| {
        let r = Report::parse(&report(0, &[tip(1, x, y)])).expect("whole");
        pad().place(&r.fingers()[0])
    };
    assert_eq!(at(-1000, 1500), (0, 0));
    assert_eq!(at(3000, -500), (4000, 2000));
    assert_eq!(at(0, 0), (1000, 1500));
    assert_eq!(at(i16::MIN, i16::MAX), (0, 0));
    assert_eq!(at(i16::MAX, i16::MIN), (4000, 2000));
}
