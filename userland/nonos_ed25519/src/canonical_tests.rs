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

//! The point decoder takes only canonical encodings, the rule of the kernel
//! decoder (NKA-2026-169): y below p, and x = 0 only with its sign bit
//! clear.

use crate::point::ge_unpack;

/// 32 bytes: `low` in byte 0, `fill` in bytes 1 to 30, `top` in byte 31.
fn enc(low: u8, fill: u8, top: u8) -> [u8; 32] {
    let mut out = [fill; 32];
    out[0] = low;
    out[31] = top;
    out
}

#[test]
fn y_at_or_above_p_is_refused() {
    // y = 3 + p (a point of large order once reduced), 1 + p, and p.
    for low in [0xf0, 0xee, 0xed] {
        assert!(ge_unpack(&enc(low, 0xff, 0x7f)).is_none(), "low byte {low:#x}");
    }
    assert!(ge_unpack(&enc(3, 0, 0)).is_some(), "y = 3 is a point");
}

#[test]
fn x_zero_with_the_sign_bit_set_is_refused() {
    assert!(ge_unpack(&enc(1, 0, 0)).is_some(), "the identity");
    assert!(ge_unpack(&enc(1, 0, 0x80)).is_none(), "the identity as -0");
    assert!(ge_unpack(&enc(0xec, 0xff, 0x7f)).is_some(), "y = p - 1, sign clear");
    assert!(ge_unpack(&enc(0xec, 0xff, 0xff)).is_none(), "y = p - 1 as -0");
}
