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

//! The Fn key of an Apple keyboard, read into the keys of its own report
//! and collection and nowhere else.

use super::layout;
use nonos_hid_decode::report::Layout;

const KEYS: &[u8] = &[
    0x05, 0x07, 0x19, 0x00, 0x29, 0xFF, 0x15, 0x00, 0x26, 0xFF, 0x00, 0x75, 0x08, 0x95, 0x06, 0x81,
    0x00,
];
const END: &[u8] = &[0xC0];

fn keyboard(report: u8) -> [u8; 8] {
    [0x05, 0x01, 0x09, 0x06, 0xA1, 0x01, 0x85, report]
}

/// One variable field `bits` wide, usage `usage` of the page `page`.
fn field(page: u16, usage: u8, bits: u8) -> [u8; 11] {
    let [low, high] = page.to_le_bytes();
    [0x06, low, high, 0x09, usage, 0x75, bits, 0x95, 0x01, 0x81, 0x02]
}

/// Where `parts`, a whole descriptor, put the Fn key, and how wide it is.
fn function(parts: &[&[u8]]) -> Option<(u16, u8)> {
    let Layout { keys, .. } = layout(&parts.concat());
    keys.and_then(|k| k.function).map(|f| (f.at, f.size))
}

#[test]
fn fn_is_usage_3_of_any_of_the_three_vendor_pages() {
    for page in [0x00FF, 0xFF00, 0xFF01] {
        for bits in [1, 8] {
            let found = function(&[&keyboard(1), KEYS, &field(page, 3, bits), END]);
            assert_eq!(found.map(|(_, size)| size), Some(bits));
        }
    }
    assert_eq!(function(&[&keyboard(1), KEYS, &field(0xFF00, 4, 8), END]), None);
    assert_eq!(function(&[&keyboard(1), KEYS, &field(0xFF02, 3, 8), END]), None);
}

#[test]
fn the_first_of_two_is_taken_and_none_wider_than_a_byte() {
    let (wide, one, two) = (field(0xFF00, 3, 16), field(0xFF00, 3, 8), field(0xFF01, 3, 8));
    assert_eq!(function(&[&keyboard(1), KEYS, &wide, END]), None);
    let first = function(&[&keyboard(1), KEYS, &one, END]);
    assert!(first.is_some());
    assert_eq!(function(&[&keyboard(1), KEYS, &one, &two, END]), first);
}

#[test]
fn fn_of_another_report_or_collection_is_not_of_these_keys() {
    let key = field(0xFF00, 3, 8);
    assert_eq!(function(&[&keyboard(1), KEYS, &[0x85, 2], &key, END]), None);
    assert_eq!(function(&[&keyboard(1), KEYS, END, &keyboard(1), &key, END]), None);
}

#[test]
fn fn_alone_makes_no_keyboard_of_a_report() {
    let alone = [&keyboard(1)[..], &field(0xFF00, 3, 8), END].concat();
    let then_keys = [&alone[..], &keyboard(2), KEYS, END].concat();
    assert_eq!(layout(&then_keys).keys.map(|k| k.id), Some(2));
}
