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

//! The encodings of a point the Ed25519 rule of NKA-2026-169 accepts: the
//! 255-bit y below p, and no x = 0 with the sign bit set. ed25519-dalek
//! reduces y on decompression, so both are read from the bytes first.

/// Whether `enc`, an A or R encoding, is canonical. y is little-endian in
/// the low 255 bits and p = 2^255 - 19 is ed ff..ff 7f. x = 0 only for
/// y = 1 and y = p - 1, so a set sign bit on either is the encoding of -0.
pub fn canonical(enc: &[u8; 32]) -> bool {
    let top = enc[31] & 0x7f;
    let middle_all_ones = enc[1..31].iter().all(|&b| b == 0xff);
    let y_at_least_p = top == 0x7f && middle_all_ones && enc[0] >= 0xed;
    let y_is_one = enc[0] == 1 && enc[1..31].iter().all(|&b| b == 0) && top == 0;
    let y_is_p_minus_one = top == 0x7f && middle_all_ones && enc[0] == 0xec;
    let negative_zero = enc[31] & 0x80 != 0 && (y_is_one || y_is_p_minus_one);
    !y_at_least_p && !negative_zero
}
