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

//! Reports of an Apple trackpad through the tracker: which finger the
//! sample is about, and what becomes of a palm.

use super::apple_pad_wire::{pad, palm, report, tip, Touch};
use nonos_hid_decode::apple_pad::{Report, Sample, Tracker};

fn new() -> Tracker {
    Tracker::new(pad())
}

fn sample(t: &mut Tracker, button: u8, touches: &[Touch]) -> Sample {
    t.step(&Report::parse(&report(button, touches)).expect("whole"))
}

#[test]
fn a_sample_is_the_finger_and_an_empty_pad_is_none() {
    let mut t = new();
    let one = Sample {
        x: 1000,
        y: 1500,
        x_max: 4000,
        y_max: 2000,
        tip: true,
        contacts: 1,
        contact_id: Some(3),
        button: true,
        confidence: true,
    };
    let hover = Touch { state: 2, ..tip(4, 9, 9) };
    assert_eq!(sample(&mut t, 1, &[hover, tip(3, 0, 0)]), one);
    let none = Sample { x_max: 4000, y_max: 2000, confidence: true, ..Sample::default() };
    assert_eq!(sample(&mut t, 0, &[hover]), none);
}

#[test]
fn the_sample_stays_on_one_finger_whatever_the_order() {
    let mut t = new();
    let (a, b) = (tip(5, 0, 0), tip(2, 900, 900));
    assert_eq!(sample(&mut t, 0, &[a]).contact_id, Some(5));
    let both = sample(&mut t, 0, &[b, a]);
    assert_eq!((both.contact_id, both.contacts, both.x), (Some(5), 2, 1000));
    assert_eq!(sample(&mut t, 0, &[b]).contact_id, Some(2));
    assert_eq!(sample(&mut t, 0, &[a, b]).contact_id, Some(2));
}

#[test]
fn a_palm_beside_a_finger_is_left_out_and_alone_has_no_confidence() {
    let mut t = new();
    let s = sample(&mut t, 0, &[palm(1, 0, 0), tip(2, 500, 0)]);
    assert_eq!((s.contact_id, s.contacts, s.confidence), (Some(2), 1, true));
    let s = sample(&mut t, 0, &[palm(1, 0, 0), palm(3, 0, 0)]);
    assert_eq!((s.tip, s.contacts, s.confidence), (true, 2, false));
}

#[test]
fn a_contact_once_a_palm_is_one_until_it_lifts() {
    let mut t = new();
    assert!(sample(&mut t, 0, &[tip(1, 0, 0)]).confidence);
    assert!(!sample(&mut t, 0, &[palm(1, 0, 0)]).confidence);
    assert!(!sample(&mut t, 0, &[tip(1, 0, 0)]).confidence);
    sample(&mut t, 0, &[]);
    assert!(sample(&mut t, 0, &[tip(1, 0, 0)]).confidence);
}
