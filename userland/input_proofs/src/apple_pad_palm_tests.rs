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

//! What is taken for a palm on an Apple trackpad: what its firmware calls
//! one, and a touch longer than a finger on either axis.

use super::apple_pad_wire::{pad, report, tip, Touch};
use nonos_hid_decode::apple_pad::{Report, Tracker};

fn palm(t: Touch) -> bool {
    let r = Report::parse(&report(0, &[t])).expect("whole");
    !Tracker::new(pad()).step(&r).confidence
}

#[test]
fn what_the_firmware_calls_a_palm_is_one_whatever_its_size() {
    let kinds: Vec<u8> = (0..=255).filter(|&kind| palm(Touch { kind, ..tip(1, 0, 0) })).collect();
    assert_eq!(kinds, [7]);
}

#[test]
fn a_touch_longer_than_a_finger_on_either_axis_is_a_palm() {
    for (size, width, is) in
        [(800, 800, false), (801, 10, true), (10, 801, true), (i16::MIN, 10, false)]
    {
        assert_eq!(palm(Touch { size, width, ..tip(1, 0, 0) }), is, "{size} {width}");
    }
}
