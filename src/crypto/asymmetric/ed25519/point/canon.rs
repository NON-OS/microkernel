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

//! Whether the 255-bit y of an encoding is below p = 2^255 - 19, read from
//! the bytes alone: p is 0xed, thirty 0xff and 0x7f, little-endian. Every
//! byte is read, whatever the earlier ones were.

pub(crate) fn below_p(s: &[u8; 32]) -> bool {
    let mut at_top = s[31] & 0x7f == 0x7f && s[0] >= 0xed;
    let mut i = 1;
    while i < 31 {
        if s[i] != 0xff {
            at_top = false;
        }
        i += 1;
    }
    !at_top
}
