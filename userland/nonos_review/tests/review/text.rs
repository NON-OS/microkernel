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

//! A text is kept as signed only when every character shows as itself:
//! controls, format characters, blanks, private use, noncharacters, the
//! unassigned planes and long runs of combining marks are refused, and the
//! joiners and emoji selectors real writing needs are kept.

use nonos_review::{read, sign, Refused, MARKS_MAX, REFUSED};

use crate::support::{forged, key, review};

/// Each written out here, apart from the table the crate refuses by, so a
/// range typed wrong there fails here.
const HIDDEN: [u32; 46] = [
    0x07, 0x09, 0x0D, 0x7F, 0x9F, 0xAD, 0x34F, 0x600, 0x605, 0x61C, 0x6DD, 0x70F, 0x890, 0x8E2,
    0x115F, 0x1160, 0x17B4, 0x180E, 0x200B, 0x200E, 0x2028, 0x2029, 0x202E, 0x2060, 0x2066, 0x206F,
    0x2800, 0x3164, 0xE000, 0xF8FF, 0xFDD0, 0xFE00, 0xFE0D, 0xFEFF, 0xFFA0, 0xFFFC, 0xFFFE,
    0x110BD, 0x13430, 0x16FE4, 0x1BCA0, 0x1D173, 0xE0041, 0xE1000, 0xEFFFD, 0x10FFFD,
];

fn kept(text: &str) -> Result<(), Refused> {
    let kp = key(1);
    let mut r = review(&kp);
    r.text = text.into();
    let signed = sign(&r, &kp).map(|_| ());
    let read_back = read(&forged(&r, &kp)).map(|_| ());
    assert_eq!(signed, read_back, "{text:?}: the writer and the reader agree");
    signed
}

fn with(c: u32) -> String {
    format!("a{}b", char::from_u32(c).expect("a char"))
}

#[test]
fn each_hidden_character_is_refused_both_ways() {
    for c in HIDDEN {
        assert_eq!(kept(&with(c)), Err(Refused::Text), "U+{c:04X}");
    }
}

#[test]
fn each_end_of_each_refused_range_is_refused() {
    for (lo, hi) in REFUSED {
        for c in [lo, hi].into_iter().filter(|c| char::from_u32(*c).is_some()) {
            assert_eq!(kept(&with(c)), Err(Refused::Text), "U+{c:04X}");
        }
    }
}

#[test]
fn combining_marks_stack_four_high_at_most() {
    let marks = |n: usize| format!("a{}", "\u{0301}".repeat(n));
    assert_eq!(kept(&marks(MARKS_MAX)), Ok(()));
    assert_eq!(kept(&marks(MARKS_MAX + 1)), Err(Refused::Text));
    assert_eq!(kept(&marks(500)), Err(Refused::Text));
    assert_eq!(kept(&[marks(MARKS_MAX), marks(MARKS_MAX)].concat()), Ok(()), "two letters");
    let mixed = format!("a{}", "\u{0301}\u{0489}\u{05B0}\u{0E49}\u{20D7}");
    assert_eq!(kept(&mixed), Err(Refused::Text), "marks of many blocks count as one run");
    assert_eq!(kept(&format!("\u{0E01}{}", "\u{0E49}".repeat(200))), Err(Refused::Text));
    assert_eq!(kept("\u{0E01}\u{0E49}\u{0E35}"), Ok(()), "Thai, two marks");
}

#[test]
fn real_writing_is_kept() {
    for good in [
        "Zwei Zeilen.\nÜber zwei Absätze, ein Stern: ★",
        "می\u{200C}خواهم",
        "क्\u{200D}ष",
        "family \u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}",
        "love \u{2764}\u{FE0F} and text \u{2764}\u{FE0E}",
        "שָׁלוֹם עולם",
        "Tie\u{0302}\u{0301}ng Vie\u{0323}\u{0302}t",
        "漢字かな交じり文 𠀀",
        "",
    ] {
        assert_eq!(kept(good), Ok(()), "{good:?}");
    }
}
