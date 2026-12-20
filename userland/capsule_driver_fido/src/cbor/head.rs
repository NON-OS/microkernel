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

//! The head of one CBOR item (RFC 8949 section 3): its major type and its
//! argument. CTAP2 sends the canonical form, which has no indefinite
//! lengths (CTAP 2.1 section 8), so that marker and the reserved values are
//! refused rather than read.

/// Major type 0 to 7, the argument, and the bytes the head took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Head {
    pub major: u8,
    pub arg: u64,
    pub len: usize,
}

/// The head at the front of `b`; None when it is cut short or refused.
pub fn head(b: &[u8]) -> Option<Head> {
    let (&first, rest) = b.split_first()?;
    let (major, info) = (first >> 5, first & 0x1F);
    let n = match info {
        0..=23 => return Some(Head { major, arg: u64::from(info), len: 1 }),
        24 => 1,
        25 => 2,
        26 => 4,
        27 => 8,
        _ => return None,
    };
    let arg = rest.get(..n)?.iter().fold(0u64, |a, &x| a << 8 | u64::from(x));
    Some(Head { major, arg, len: 1 + n })
}
