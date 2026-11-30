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

//! Which stream a new conversation names, and the frames a named stream and
//! stream 0 go in.

use crate::browser::net::mixnet::frames::{numbered, reset};
use crate::browser::net::mixnet::streams::{lowest_free, STREAMS};

#[test]
fn a_new_conversation_names_the_lowest_free_stream_and_no_more_than_the_proxy_gives() {
    assert_eq!(lowest_free(&[]), Some(1));
    assert_eq!(lowest_free(&[1, 2, 4]), Some(3));
    let all: Vec<u32> = (1..=STREAMS).collect();
    assert_eq!(lowest_free(&all), None);
    /* The proxy gives one caller eight, stream 0 among them. */
    const { assert!(STREAMS < 8) };
}

#[test]
fn a_named_stream_goes_in_the_new_frames_and_stream_0_in_the_old() {
    assert_eq!(reset(0), vec![1]);
    assert_eq!(reset(3), vec![3, 3, 0, 0, 0]);
    assert_eq!(numbered(0, 5, b"x"), vec![2, 5, 0, 0, 0, b'x']);
    assert_eq!(numbered(2, 5, b"x"), vec![4, 2, 0, 0, 0, 5, 0, 0, 0, b'x']);
}
