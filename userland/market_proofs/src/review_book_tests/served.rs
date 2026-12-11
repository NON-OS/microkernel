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

//! The answer to GET_REVIEWS: as many newest reviews as fit, each whole.

use nonos_market_proto::{parse_reviews, reviews_body};

use crate::reviews_fit::fitted;

#[test]
fn as_many_newest_as_fit_and_never_a_part() {
    let (a, b, c) = (vec![1u8; 100], vec![2u8; 100], vec![3u8; 100]);
    let all: Vec<&[u8]> = vec![&a, &b, &c];
    assert_eq!(fitted(&all, 2 + 3 * 102), all);
    assert_eq!(
        fitted(&all, 2 + 3 * 102 - 1),
        vec![&a[..], &b[..]],
        "the third would not fit whole"
    );
    assert!(fitted(&all, 1).is_empty());
    let body = reviews_body(&fitted(&all, 250)).expect("encodes");
    assert!(body.len() <= 250);
    assert_eq!(parse_reviews(&body).map(|r| r.len()), Some(2));
}
