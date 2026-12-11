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

//! The point decoder takes only canonical encodings (RFC 8032 5.1.3): y below
//! p, and x = 0 only with its sign bit clear. An encoding of y + p, which the
//! field decoder would reduce to y, is refused even when y is the y of a
//! point of large order (NKA-2026-169).

use crate::crypto::asymmetric::ed25519::{ge_unpack, verify, KeyPair, Signature};

/// y as 32 little-endian bytes, the sign bit `sign`.
fn enc(y: &[u8], sign: bool) -> [u8; 32] {
    let mut out = [0u8; 32];
    out[..y.len()].copy_from_slice(y);
    out[31] |= (sign as u8) << 7;
    out
}

/// y + p for a small y: p = 2^255 - 19, so y + p is y - 19 + 2^255, written
/// in the low 255 bits as 0xff..ff7f with its lowest byte y + 0xed.
fn plus_p(y: u8) -> [u8; 32] {
    let mut out = [0xffu8; 32];
    out[0] = 0xed + y;
    out[31] = 0x7f;
    out
}

#[test]
fn y_at_or_past_p_is_refused_even_for_a_point_of_large_order() {
    assert!(ge_unpack(&enc(&[3], false)).is_some(), "y = 3 is a point");
    assert!(ge_unpack(&plus_p(3)).is_none(), "y = 3 + p, the same point, written past p");
    assert!(ge_unpack(&enc(&[1], false)).is_some(), "y = 1, the identity");
    assert!(ge_unpack(&plus_p(1)).is_none(), "y = 1 + p");
    assert!(ge_unpack(&plus_p(0)).is_none(), "y = p");
}

#[test]
fn x_zero_with_its_sign_bit_set_is_refused() {
    assert!(ge_unpack(&enc(&[1], true)).is_none(), "-0: the identity with the sign bit");
    let mut minus_one = plus_p(0);
    minus_one[0] = 0xec;
    assert!(ge_unpack(&minus_one).is_some(), "y = p - 1, x = 0, sign clear");
    minus_one[31] |= 0x80;
    assert!(ge_unpack(&minus_one).is_none(), "y = p - 1, x = 0, sign set");
}

#[test]
fn a_signature_with_a_non_canonical_r_is_refused() {
    let k = KeyPair::from_seed([7u8; 32]);
    let msg = b"a message";
    let sig = crate::crypto::asymmetric::ed25519::sign(&k, msg);
    assert!(verify(&k.public, msg, &sig));
    let forged = Signature { r: plus_p(3), s: sig.s };
    assert!(!verify(&k.public, msg, &forged));
}
