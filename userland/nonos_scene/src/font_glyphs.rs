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

//! The pixel font's glyphs, five rows of three pixels each.

/// The glyph of `ch`: bit `row * 3 + column` set where it is lit.
#[rustfmt::skip]
pub fn glyph(ch: u8) -> u16 {
    match ch.to_ascii_uppercase() {
        b' ' => 0x0000, b'!' => 0x2092, b'"' => 0x002d,
        b'\'' => 0x0012, b',' => 0x1400, b'-' => 0x01c0,
        b'.' => 0x2000, b'/' => 0x12a4, b'0' => 0x7b6f,
        b'1' => 0x749a, b'2' => 0x73e7, b'3' => 0x79a7,
        b'4' => 0x49ed, b'5' => 0x79cf, b'6' => 0x7bcf,
        b'7' => 0x2527, b'8' => 0x7bef, b'9' => 0x79ef,
        b':' => 0x0410, b'?' => 0x21a7, b'A' => 0x5bef,
        b'B' => 0x3aeb, b'C' => 0x724f, b'D' => 0x3b6b,
        b'E' => 0x72cf, b'F' => 0x12cf, b'G' => 0x7b4f,
        b'H' => 0x5bed, b'I' => 0x7497, b'J' => 0x7b24,
        b'K' => 0x5aed, b'L' => 0x7249, b'M' => 0x5bfd,
        b'N' => 0x5b6b, b'O' => 0x7b6f, b'P' => 0x13ef,
        b'Q' => 0x4f6f, b'R' => 0x5aeb, b'S' => 0x79cf,
        b'T' => 0x2497, b'U' => 0x7b6d, b'V' => 0x2b6d,
        b'W' => 0x5fed, b'X' => 0x5aad, b'Y' => 0x24ad,
        b'Z' => 0x72a7, b'[' => 0x324b, b']' => 0x6926,
        _ => 0,
    }
}
