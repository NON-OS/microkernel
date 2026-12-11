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
//! What the selector reads of mio is exactly what net.sockets writes: every
//! A net.sockets reply names a socket only with a whole, nonzero handle
//! (NKA-2026-143): a short body read as 0 and was registered as a socket.

use crate::handle::handle_at;

const BODY: usize = 20;

fn reply(body: &[u8]) -> Vec<u8> {
    let mut r = vec![0u8; BODY];
    r.extend_from_slice(body);
    r
}

#[test]
fn a_whole_handle_is_read() {
    assert_eq!(handle_at(&reply(&7u32.to_le_bytes()), BODY), Some(7));
    assert_eq!(handle_at(&reply(&[1, 0, 0, 0, 9]), BODY), Some(1), "trailing bytes ignored");
    assert_eq!(handle_at(&reply(&u32::MAX.to_le_bytes()), BODY), Some(u32::MAX));
}

#[test]
fn every_short_body_and_a_zero_name_no_handle() {
    for len in 0..4 {
        assert_eq!(handle_at(&reply(&[5, 5, 5, 5][..len]), BODY), None, "{len} bytes");
    }
    assert_eq!(handle_at(&reply(&[0, 0, 0, 0]), BODY), None, "0 is never handed out");
    assert_eq!(handle_at(&[], usize::MAX), None, "an offset past usize does not wrap");
}
