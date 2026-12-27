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

//! The Caps Lock light a keyboard's report descriptor lays out: its report
//! ID, its bit and how long its output report is, whichever way the LED
//! usages are given; and the report that shows it, inside its bounds.

use super::vectors::{KEYBOARD, KEYBOARD_LISTED_LEDS as LISTED};
use crate::descriptors::report::{parse, Leds};

fn with_outputs(before: &[u8], leds: &[u8], app: u8) -> Vec<u8> {
    let mut d = vec![0x05, 0x01, 0x09, app, 0xA1, 0x01, 0x15, 0x00, 0x25, 0x01];
    d.extend_from_slice(before);
    d.extend_from_slice(leds);
    d.extend_from_slice(&[
        0x05, 0x07, 0x19, 0x04, 0x29, 0x04, 0x75, 0x01, 0x95, 0x01, 0x81, 0x02, 0xC0,
    ]);
    d
}

const CAPS_OUT: [u8; 8] = [0x05, 0x08, 0x09, 0x02, 0x75, 0x01, 0x95, 0x01];

#[test]
fn the_appendix_keyboard_lights_caps_lock_in_bit_one_of_one_byte() {
    let l = parse(KEYBOARD).expect("the appendix keyboard");
    assert_eq!(l.leds, Some(Leds { id: 0, caps: 1, len: 1 }));
    let leds = l.leds.unwrap();
    assert_eq!(leds.report(false, true).map(|(b, n)| (b[0], n)), Some((0x02, 1)));
    assert_eq!(leds.report(false, false).map(|(b, n)| (b[0], n)), Some((0x00, 1)));
}

#[test]
fn listed_leds_under_a_report_id_send_that_id_first() {
    let l = parse(LISTED).expect("the listed keyboard");
    assert_eq!(l.leds, Some(Leds { id: 1, caps: 1, len: 1 }));
    let (bytes, n) = l.leds.unwrap().report(l.ids, true).expect("a report");
    assert_eq!(&bytes[..n], &[1, 0x02]);
}

#[test]
fn a_caps_bit_after_other_outputs_is_found_where_it_lies() {
    let before = [0x05, 0x08, 0x09, 0x01, 0x75, 0x01, 0x95, 0x09, 0x91, 0x02];
    let d = with_outputs(&before, &[CAPS_OUT.as_slice(), &[0x91, 0x02]].concat(), 0x06);
    let l = parse(&d).expect("a keyboard");
    assert_eq!(l.leds, Some(Leds { id: 0, caps: 9, len: 2 }));
    let (bytes, n) = l.leds.unwrap().report(false, true).unwrap();
    assert_eq!(&bytes[..n], &[0x00, 0x02]);
}

#[test]
fn no_light_is_taken_from_a_constant_a_feature_or_another_collection() {
    let constant = with_outputs(&[], &[CAPS_OUT.as_slice(), &[0x91, 0x03]].concat(), 0x06);
    let feature = with_outputs(&[], &[CAPS_OUT.as_slice(), &[0xB1, 0x02]].concat(), 0x06);
    let mouse = with_outputs(&[], &[CAPS_OUT.as_slice(), &[0x91, 0x02]].concat(), 0x02);
    for d in [constant, feature, mouse] {
        assert_eq!(parse(&d).expect("walks").leds, None);
    }
}

#[test]
fn an_output_report_too_long_to_send_gives_no_light_report() {
    let long = [0x75, 0x08, 0x95, 0x0A, 0x05, 0x08, 0x09, 0x05, 0x91, 0x02];
    let d = with_outputs(&[], &[CAPS_OUT.as_slice(), &[0x91, 0x02], &long].concat(), 0x06);
    let leds = parse(&d).expect("walks").leds.expect("the light is declared");
    assert_eq!(leds.len, 11);
    assert_eq!(leds.report(false, true), None, "eleven bytes is past what is sent");
}

#[test]
fn outputs_past_the_report_ids_kept_are_not_refused_as_before() {
    let mut outs = Vec::new();
    for id in 1..=12u8 {
        outs.extend_from_slice(&[0x85, id, 0x75, 0x01, 0x95, 0x01, 0x91, 0x02]);
    }
    let d = with_outputs(&[0x85, 0x20], &outs, 0x06);
    assert!(parse(&d).is_ok(), "an Output item never refused a descriptor");
}
