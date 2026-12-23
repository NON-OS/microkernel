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

//! The window scale a peer announces in its SYN (RFC 7323 2.2): read only
//! from an option three bytes long, held to a shift of 14, and not read
//! past an end-of-list.

use crate::peer::{encode, Seg, LOCAL, REMOTE, SYN};

/// The shift the capsule's parser reads from a SYN carrying `options`.
fn read(options: &[u8]) -> Option<u8> {
    let mut s = Seg::from_peer(80, 1, 0, SYN, &[]);
    s.options = options.to_vec();
    let bytes = encode(&s);
    crate::tcp::parse(&REMOTE, &LOCAL, &bytes).ok().expect("parses").0.wscale
}

#[test]
fn a_window_scale_is_read_from_three_bytes_and_held_to_fourteen() {
    assert_eq!(read(&[1, 3, 3, 7]), Some(7));
    assert_eq!(read(&[3, 4, 7, 0]), None, "four bytes long is not a window scale");
    assert_eq!(read(&[1, 3, 3, 20]), Some(14), "a shift past 14 is held to 14");
}

#[test]
fn nothing_is_read_past_the_end_of_the_list() {
    assert_eq!(read(&[0, 2, 3, 3, 7, 0, 0, 0]), None, "a window scale after the end");
}
