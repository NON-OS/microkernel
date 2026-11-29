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

//! The SOCKS methods the front speaks, and RFC 1929 username and password
//! taken as the stream's isolation tag (circuit/isolation.rs).

use super::super::socks::front::Front;
use super::super::socks_fake::fake;
use super::super::socks_frames::{bytes, connect_example, handshake, PID};

#[test]
fn a_caller_offering_no_method_it_speaks_is_refused_and_closed() {
    /* GSSAPI alone: neither no-authentication nor username and password. */
    let (mut front, mut t) = (Front::default(), fake());
    assert_eq!(front.serve(&mut t, PID, &bytes(&[5, 1, 1])), [1, 5, 0xFF]);
}

#[test]
fn a_username_and_password_are_taken_as_the_streams_tag() {
    /* Offered beside no-authentication, username and password is chosen,
     * any pair is accepted (RFC 1929, as Tor does), and the pair reaches the
     * open as the tag, each half behind its length. */
    let (mut front, mut t) = (Front::default(), fake());
    assert_eq!(front.serve(&mut t, PID, &bytes(&[5, 2, 0, 2])), [0, 5, 2]);
    assert_eq!(front.serve(&mut t, PID, &bytes(&[1, 2, b'a', b'b', 1, b'c'])), [0, 1, 0]);
    front.serve(&mut t, PID, &bytes(&connect_example()));
    assert_eq!(t.tag, [2, b'a', b'b', 1, b'c']);
    assert_eq!(t.opened.len(), 1);
}

#[test]
fn no_tag_is_given_when_no_username_is() {
    let (mut front, mut t) = (Front::default(), fake());
    handshake(&mut front, &mut t);
    assert!(t.tag.is_empty());
}
