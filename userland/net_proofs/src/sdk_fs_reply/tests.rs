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

//! The SDK file client's reply checks on replies vfs writes and on replies
//! it does not: short, foreign, of another op, refused, or naming a count.

use super::fs::{body, frame, word, wrote, BODY_OFF, OPS};

/// A reply as vfs writes one (capsule_vfs protocol/encode.rs): the request
/// header with its op, then the status and the body.
fn reply(op: u16, status: i32, data: &[u8]) -> Vec<u8> {
    let mut r = frame(op, &[]);
    r.extend_from_slice(&status.to_le_bytes());
    r.extend_from_slice(data);
    r
}

#[test]
fn a_reply_of_the_op_asked_is_taken() {
    for op in OPS {
        assert_eq!(body(&reply(op, 0, &[1, 2, 3]), op), Ok(&[1u8, 2, 3][..]), "op {op}");
    }
}

#[test]
fn a_short_foreign_or_refused_reply_is_not() {
    let r = reply(OPS[2], 0, &[7; 8]);
    assert_eq!(body(&r[..BODY_OFF - 1], OPS[2]), Err(1), "short of its status");
    assert_eq!(body(&r, OPS[3]), Err(2), "another op");
    let mut foreign = r.clone();
    foreign[0] ^= 1;
    assert_eq!(body(&foreign, OPS[2]), Err(2), "another magic");
    let mut later = r.clone();
    later[4] = 2;
    assert_eq!(body(&later, OPS[2]), Err(2), "another version");
    assert_eq!(body(&reply(OPS[2], -2, &[]), OPS[2]), Err(3), "refused");
}

#[test]
fn a_value_is_read_only_from_a_body_that_holds_it() {
    for short in 0..4 {
        assert_eq!(word(&[9; 4][..short]), None, "{short} bytes");
    }
    assert_eq!(word(&5u32.to_le_bytes()), Some(5));
    assert_eq!(wrote(&8u32.to_le_bytes(), 8), Some(8));
    assert_eq!(wrote(&9u32.to_le_bytes(), 8), None, "more written than sent");
    assert_eq!(wrote(&[8, 0, 0], 8), None, "a count cut short");
}
