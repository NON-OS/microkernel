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
//! The method a greeting is answered with, and RFC 1929 username and
//! password read as one unambiguous tag (server/socks/auth.rs).

use crate::wire::{greeting, method_reply};

#[test]
fn username_and_password_is_chosen_whenever_offered() {
    use crate::wire::METHOD_USER_PASS;
    let both = greeting(&[5, 2, 0, METHOD_USER_PASS]).unwrap().unwrap();
    assert_eq!(both.method(), Some(METHOD_USER_PASS));
    assert_eq!(
        greeting(&[5, 1, METHOD_USER_PASS]).unwrap().unwrap().method(),
        Some(METHOD_USER_PASS)
    );
    assert_eq!(greeting(&[5, 1, 0]).unwrap().unwrap().method(), Some(0));
    assert_eq!(greeting(&[5, 1, 1]).unwrap().unwrap().method(), None, "GSSAPI alone");
    assert_eq!(method_reply(None), [5, 0xFF]);
}

#[test]
fn a_username_and_password_become_one_unambiguous_tag() {
    use crate::auth_wire::{user_pass, AUTH_OK};
    assert_eq!(
        user_pass(&[1, 2, b'a', b'b', 1, b'c']),
        Some(Ok((vec![2, b'a', b'b', 1, b'c'], 6)))
    );
    /* "ab"+"c" and "a"+"bc" are different pairs, and give different tags. */
    let (x, _) = user_pass(&[1, 2, b'a', b'b', 1, b'c']).unwrap().unwrap();
    let (y, _) = user_pass(&[1, 1, b'a', 2, b'b', b'c']).unwrap().unwrap();
    assert_ne!(x, y);
    assert_eq!(
        user_pass(&[1, 0, 0]),
        Some(Ok((vec![0, 0], 3))),
        "empty is allowed, as Tor allows it"
    );
    assert_eq!(user_pass(&[5, 0, 0]), Some(Err(())), "not RFC 1929's version");
    assert_eq!(AUTH_OK, [1, 0]);
}

#[test]
fn no_username_and_password_is_read_past_what_arrived() {
    use crate::auth_wire::user_pass;
    let mut buf = vec![1u8, 255];
    buf.extend_from_slice(&[b'u'; 255]);
    buf.push(255);
    buf.extend_from_slice(&[b'p'; 255]);
    for cut in 0..buf.len() {
        assert_eq!(user_pass(&buf[..cut]), None, "{cut}");
    }
    assert_eq!(user_pass(&buf).unwrap().unwrap().1, buf.len());
}
