// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The reason of a refusal: how long it stays, and how the firmware gets it.

#[path = "../../src/boot/util/reason.rs"]
mod reason;

use reason::{console_hold_s, ResetData, HOLD_S, REASON_UNITS};

fn units(data: &ResetData) -> Vec<u16> {
    data.as_bytes().chunks(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect()
}

#[test]
fn the_reset_data_is_a_char16_string_that_ends_in_nul() {
    let data = ResetData::new("kernel not found");
    let expected: Vec<u16> = "kernel not found\0".encode_utf16().collect();
    assert_eq!(units(&data), expected);
}

#[test]
fn a_reason_of_any_length_ends_in_one_nul() {
    for n in [0, 1, REASON_UNITS - 1, REASON_UNITS, 4 * REASON_UNITS] {
        let got = units(&ResetData::new(&"a".repeat(n)));
        assert_eq!(got.len(), n.min(REASON_UNITS - 1) + 1);
        assert_eq!(got.iter().position(|&u| u == 0), Some(got.len() - 1), "{n}");
    }
}

#[test]
fn what_is_not_printable_ascii_is_shown_as_a_mark() {
    assert_eq!(units(&ResetData::new("a\0é\nb")), "a???b\0".encode_utf16().collect::<Vec<_>>());
}

#[test]
fn a_reason_no_screen_showed_is_held_on_the_console() {
    assert_eq!(console_hold_s(false), HOLD_S);
    assert_eq!(console_hold_s(true), 0);
    assert_eq!(HOLD_S, 30);
}

/// A machine on a serial console alone gets the menu on the next boot too.
#[test]
fn the_next_menu_is_asked_for_before_the_screen_is_looked_at() {
    let source = include_str!("../../src/display/boot/error.rs");
    let at = |what: &str| source.find(what).unwrap();
    assert!(at("    ask_menu_next();") < at("    if !seen {"));
}
