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

//! The report of an Apple trackpad read field by field, and every report
//! that is not whole refused whole.

use super::apple_pad_wire::{record, report, tip, Touch};
use nonos_hid_decode::apple_pad::{Finger, Report};

#[test]
fn every_field_of_every_finger_is_read_from_its_place() {
    let a =
        Touch { id: 9, state: 5, kind: 1, x: -2000, y: 1234, size: 777, width: 206, pressure: -3 };
    let b = tip(200, 5, -6);
    let r = Report::parse(&report(0, &[a, b])).expect("a whole report");
    let first = Finger {
        id: 9,
        state: 5,
        kind: 1,
        x: -2000,
        y: 1234,
        rel_x: -11,
        rel_y: 12,
        tool_major: 1301,
        tool_minor: 1402,
        orientation: 16384,
        touch_major: 777,
        touch_minor: 206,
        pressure: -3,
    };
    assert_eq!(r.fingers()[0], first);
    let second = r.fingers()[1];
    assert_eq!((second.id, second.x, second.y, second.pressure), (200, 5, -6, 100));
    assert_eq!(r.fingers().len(), 2);
}

#[test]
fn the_click_is_bit_0_of_the_buttons_and_no_other() {
    let button = |b| Report::parse(&report(b, &[])).map(|r| r.button);
    assert_eq!(button(0x00), Some(false));
    assert_eq!(button(0x01), Some(true));
    assert_eq!(button(0xfe), Some(false));
}

#[test]
fn a_report_of_any_length_but_whole_fingers_is_refused() {
    let whole = report(0, &[tip(1, 0, 0), tip(2, 0, 0)]);
    for len in 0..whole.len() {
        assert_eq!(Report::parse(&whole[..len]), None, "{len} bytes");
    }
    assert!(Report::parse(&whole).is_some());
    let mut long = whole;
    long.push(0);
    assert_eq!(Report::parse(&long), None);
}

#[test]
fn sixteen_fingers_are_read_and_seventeen_refused() {
    let many = |n: u8| (0..n).map(|i| tip(i, 0, 0)).collect::<Vec<_>>();
    let r = Report::parse(&report(0, &many(16))).expect("sixteen");
    assert_eq!(r.fingers().len(), 16);
    assert_eq!(Report::parse(&report(0, &many(17))), None);
    /* Seventeen records of which the header counts one. */
    let mut few = report(0, &many(17));
    few[22] = 1;
    assert_eq!(Report::parse(&few), None);
}

#[test]
fn records_past_the_count_are_not_read_and_a_count_past_them_is_refused() {
    let mut spare = report(0, &[tip(1, 0, 0)]);
    spare.extend(record(&tip(1, 9, 9)));
    let r = Report::parse(&spare).expect("a spare record");
    assert_eq!(r.fingers().len(), 1);
    for count in [3, 255] {
        spare[22] = count;
        assert_eq!(Report::parse(&spare), None);
    }
}

#[test]
fn another_report_id_is_refused() {
    for id in (0..=255).filter(|&id| id != 0x75) {
        let mut r = report(0, &[]);
        r[0] = id;
        assert_eq!(Report::parse(&r), None, "{id:#x}");
    }
}

#[test]
fn a_finger_is_down_from_landing_to_lifting_and_with_a_size() {
    let down = |state, size| {
        let t = Touch { state, size, ..tip(1, 0, 0) };
        Report::parse(&report(0, &[t])).expect("whole").down().count() == 1
    };
    let states: Vec<u8> = (0..=255).filter(|&s| down(s, 300)).collect();
    assert_eq!(states, [3, 4, 5]);
    assert!(!down(4, 0));
}

#[test]
fn two_fingers_down_under_one_id_are_refused_and_one_gone_is_not() {
    let (a, b) = (tip(7, 0, 0), tip(7, 500, 500));
    assert_eq!(Report::parse(&report(0, &[a, b])), None);
    assert_eq!(Report::parse(&report(0, &[a, tip(1, 0, 0), b])), None);
    let gone = Touch { state: 7, ..a };
    assert!(Report::parse(&report(0, &[gone, b])).is_some());
}
