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

//! The code is eight digits, shown in two groups, typed with or without
//! the hyphen, and every code is as likely as any other.

use super::fixtures::bytes;
use crate::{Code, MeshError};

#[test]
fn a_code_is_typed_as_it_is_shown() {
    let code = Code::fresh(&bytes(7, 2)).expect("fresh bytes make a code");
    let shown = code.shown();
    assert_eq!(shown.len(), 9);
    assert!(shown.bytes().enumerate().all(|(i, b)| (i == 4) == (b == b'-')), "{shown}");
    assert!(Code::typed(&shown) == Some(code.clone()));
    assert!(Code::typed(&shown.replace('-', "")) == Some(code.clone()));
    assert!(Code::typed(&shown.replace('-', " ")) == Some(code));
}

#[test]
fn what_is_not_eight_digits_is_no_code() {
    for text in ["", "1234-567", "1234-56789", "1234-567a", "12345678\n", "١٢٣٤٥٦٧٨"] {
        assert!(Code::typed(text).is_none(), "{text:?}");
    }
    assert!(Code::typed("0000-0000").is_some());
}

#[test]
fn every_digit_comes_up_in_every_place() {
    let mut seen = [[0u32; 10]; 8];
    for seed in 0..400u16 {
        let shown = Code::fresh(&bytes(seed, 2)).expect("a code").shown().replace('-', "");
        for (place, digit) in shown.bytes().enumerate() {
            seen[place][usize::from(digit - b'0')] += 1;
        }
    }
    let (least, most) =
        seen.iter().flatten().fold((u32::MAX, 0), |(l, m), n| (l.min(*n), m.max(*n)));
    assert!(least >= 15 && most <= 75, "40 is the mean: {least} to {most}");
}

#[test]
fn a_draw_past_the_last_whole_span_is_passed_over() {
    let mut random = [0xff; 32];
    assert_eq!(Code::fresh(&random).err(), Some(MeshError::Key), "no draw is in a whole span");
    random[24..].copy_from_slice(&12_345_678u64.to_be_bytes());
    let code = Code::fresh(&random).expect("the fourth draw is taken");
    assert_eq!(code.shown(), "1234-5678");
}
