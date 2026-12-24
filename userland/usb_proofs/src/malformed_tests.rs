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

//! A device whose configuration descriptor does not hold together: a total
//! length past the bytes or under the header, a record of length 0 or 1, a
//! record running past the total, or a configuration with no endpoints. The
//! walk refuses the first four whole and finds nothing in the fifth; the
//! driver says the refusal in plain words on the console and uses the
//! device for nothing. The usb_hid_config fuzz target holds the walk to
//! never reading past the bytes.

use crate::descriptors::hid_bindings;

const CLASSIFY: &str =
    include_str!("../../capsule_driver_usb_hid/src/orchestrator/enumerate/classify.rs");

/// A configuration header of `total` bytes, then `rest`.
fn config(total: u16, rest: &[u8]) -> Vec<u8> {
    let [lo, hi] = total.to_le_bytes();
    let mut raw = vec![9, 2, lo, hi, 1, 1, 0, 0x80, 50];
    raw.extend_from_slice(rest);
    raw
}

/// An interface (HID boot keyboard) and its interrupt IN endpoint.
const KEYBOARD: [u8; 16] = [9, 4, 0, 0, 1, 3, 1, 1, 0, 7, 5, 0x81, 3, 8, 0, 10];

#[test]
fn a_configuration_whose_lengths_do_not_hold_together_is_refused_whole() {
    let good = config(25, &KEYBOARD);
    assert_eq!(hid_bindings(&good).map(|b| b.len()), Ok(1), "the keyboard, well formed");
    let past = config(9 + 16 + 1, &KEYBOARD);
    let under = config(8, &KEYBOARD);
    let mut zero = KEYBOARD;
    zero[9] = 0;
    let mut one = KEYBOARD;
    one[9] = 1;
    let mut long = KEYBOARD;
    long[9] = 9;
    for (raw, what) in [
        (past, "a total past the bytes"),
        (under, "a total under the header"),
        (config(25, &zero), "a record of length 0"),
        (config(25, &one), "a record of length 1"),
        (config(25, &long), "a record past the total"),
    ] {
        assert!(hid_bindings(&raw).is_err(), "{what}");
    }
}

#[test]
fn a_configuration_with_no_endpoints_binds_nothing_and_is_not_refused() {
    let raw = config(18, &KEYBOARD[..9]);
    assert_eq!(hid_bindings(&raw).map(|b| b.len()), Ok(0));
}

#[test]
fn the_driver_says_a_refused_configuration_in_plain_words() {
    let arm = CLASSIFY.find("Err(()) => {").expect("the refusal has its own arm");
    let body = &CLASSIFY[arm..arm + CLASSIFY[arm..].find('}').expect("the arm ends")];
    assert!(body.contains("say_port(place.root_port, MALFORMED);"), "{body}");
    assert!(body.contains("return Outcome::NotHid;"), "{body}");
    assert!(
        CLASSIFY.contains("b\"its configuration descriptor is malformed; the device is not used\"")
    );
    let hub = CLASSIFY.find("_ if is_hub(raw)").expect("the hub arm");
    assert!(hub < arm, "a hub is driver.usb_hub0's and is not called malformed");
}
