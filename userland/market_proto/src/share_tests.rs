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

use alloc::vec;

use crate::{parse_share_answer, parse_share_ask, share_answer, share_ask};

#[test]
fn the_ask_is_an_index_and_nothing_else() {
    assert_eq!(parse_share_ask(&share_ask(0)), Some(0));
    assert_eq!(parse_share_ask(&share_ask(513)), Some(513));
    for bad in [&b""[..], b"\x01", b"\x01\x02\x03"] {
        assert_eq!(parse_share_ask(bad), None, "{bad:?}");
    }
}

#[test]
fn a_page_reads_back_with_its_total() {
    let (a, b) = (b"NRV1a".as_slice(), b"NRV1bb".as_slice());
    let body = share_answer(7, &[a, b]).unwrap();
    assert_eq!(parse_share_answer(&body), Some((7, vec![a, b])));
    assert_eq!(parse_share_answer(&share_answer(0, &[]).unwrap()), Some((0, vec![])));
    assert_eq!(share_answer(1, &[a, b]), None, "more records than the total");
    assert_eq!(share_answer(70_000, &[a]), None, "a total past u16");
}

#[test]
fn a_bent_answer_is_refused() {
    let body = share_answer(2, &[b"NRV1a".as_slice(), b"NRV1b"]).unwrap();
    for cut in 0..body.len() {
        assert_eq!(parse_share_answer(body.get(..cut).unwrap()), None, "cut at {cut}");
    }
    let low = [&[1u8, 0][..], body.get(2..).unwrap()].concat();
    assert_eq!(parse_share_answer(&low), None, "a total under the records");
    assert_eq!(parse_share_answer(&[body.as_slice(), b"x"].concat()), None, "trailing");
}
