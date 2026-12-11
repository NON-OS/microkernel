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

//! The Ed25519 edges: a small-order key, a small-order R and a scalar not
//! reduced below the group order are refused, so no signature verifies for
//! every message and none has a second form.

use crate::support::{key, review};
use nonos_review::{read, Refused, SIG_LEN};

/// The group order L, little endian.
const L: [u8; 32] = [
    0xed, 0xd3, 0xf5, 0x5c, 0x1a, 0x63, 0x12, 0x58, 0xd6, 0x9c, 0xf7, 0xa2, 0xde, 0xf9, 0xde, 0x14,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10,
];

/// The identity point, of order one.
const IDENTITY: [u8; 32] = {
    let mut p = [0; 32];
    p[0] = 1;
    p
};

fn with_sig(key: [u8; 32], r: [u8; 32], s: [u8; 32]) -> Vec<u8> {
    let mut rv = review(&crate::support::key(1));
    rv.key = key;
    let mut b = rv.unsigned().expect("unsigned");
    b.extend_from_slice(&r);
    b.extend_from_slice(&s);
    b
}

#[test]
fn the_identity_key_with_the_identity_signature_is_refused() {
    assert_eq!(read(&with_sig(IDENTITY, IDENTITY, [0; 32])), Err(Refused::Signature));
}

#[test]
fn a_scalar_past_the_group_order_is_refused() {
    let b = crate::support::signed(1);
    let at = b.len() - 32;
    let mut s: [u8; 32] = b[at..].try_into().expect("32");
    let mut carry = 0u16;
    for (x, l) in s.iter_mut().zip(L) {
        let v = u16::from(*x) + u16::from(l) + carry;
        *x = v as u8;
        carry = v >> 8;
    }
    let mut f = b.clone();
    f[at..].copy_from_slice(&s);
    assert_eq!(read(&f), Err(Refused::Signature), "s + L is the same signature in a second form");
    assert!(read(&b).is_ok());
}

#[test]
fn a_zero_signature_is_refused() {
    let kp = key(1);
    let rv = review(&kp);
    let mut b = rv.unsigned().expect("unsigned");
    b.extend_from_slice(&[0; SIG_LEN]);
    assert_eq!(read(&b), Err(Refused::Signature));
}
