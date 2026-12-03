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

//! A reply's layout.

use crate::protocol::{reply, u32_at, HEADER, MAGIC};

#[test]
fn a_reply_is_the_header_a_status_and_the_body() {
    let mut out = [0u8; 64];
    let n = reply(&mut out, 3, 9, -8, &[0xAA, 0xBB]).unwrap();
    assert_eq!(n, HEADER + 4 + 2);
    assert_eq!(u32_at(&out, 0), Some(MAGIC));
    assert_eq!(u32_at(&out, 8), Some(9));
    assert_eq!(u32_at(&out, 12), Some(6));
    assert_eq!(i32::from_le_bytes(out[16..20].try_into().unwrap()), -8);
    assert_eq!(&out[20..22], &[0xAA, 0xBB]);
    assert_eq!(reply(&mut [0u8; 21], 3, 9, 0, &[1, 2]), None, "does not fit");
}
