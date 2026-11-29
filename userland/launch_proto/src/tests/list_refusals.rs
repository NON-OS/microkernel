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

//! A malformed list reply is refused whole, never read short.

use super::*;

#[test]
fn a_count_that_does_not_match_the_entries_is_refused() {
    let b = list(2, &[CALC, TERM]);
    let mut more = b.clone();
    more[4] = 3;
    assert_eq!(read_list_reply(&more, None).unwrap_err(), WireError::Short);
    let mut fewer = b.clone();
    fewer[4] = 1;
    assert_eq!(read_list_reply(&fewer, None).unwrap_err(), WireError::Trailing);
    let mut huge = b.clone();
    huge[4..6].copy_from_slice(&((ENTRIES_MAX + 1) as u16).to_le_bytes());
    assert_eq!(read_list_reply(&huge, None).unwrap_err(), WireError::Count);
}

#[test]
fn a_length_past_the_end_is_refused_not_cut() {
    let b = list(2, &[CALC]);
    for cut in 0..b.len() {
        assert!(read_list_reply(&b[..cut], None).is_err(), "cut at {cut}");
    }
    let mut long = b.clone();
    long[8] = 200;
    assert_eq!(read_list_reply(&long, None).unwrap_err(), WireError::Short);
}

#[test]
fn a_kind_an_open_flag_or_a_label_out_of_range_is_refused() {
    let b = list(2, &[CALC]);
    for k in [0u8, 4, 0xFF] {
        let mut x = b.clone();
        x[6] = k;
        assert_eq!(read_list_reply(&x, None).unwrap_err(), WireError::Kind, "kind {k}");
    }
    let mut x = b.clone();
    x[7] = 2;
    assert_eq!(read_list_reply(&x, None).unwrap_err(), WireError::Open);
    let mut x = b.clone();
    x[8] = 0;
    x.truncate(9);
    assert_eq!(read_list_reply(&x, None).unwrap_err(), WireError::Label, "empty label");
    let mut x = b.clone();
    x[9] = b'\n';
    assert_eq!(read_list_reply(&x, None).unwrap_err(), WireError::Label, "a control byte");
}
