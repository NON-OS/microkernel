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

//! A table sealed from any bytes, so the parsers read past their header
//! check: the signature asked for, a length that is the bytes held, and a
//! checksum byte that sums the whole to zero.

use alloc::vec::Vec;

use crate::arch::aarch64::acpi::sdt::HEADER;

/// `data` with `sig` at 0, its own length at 4 and the sum fixed at 9.
pub fn seal(sig: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut t = data.to_vec();
    if t.len() < HEADER {
        t.resize(HEADER, 0);
    }
    t[..4].copy_from_slice(sig);
    let len = t.len() as u32;
    t[4..8].copy_from_slice(&len.to_le_bytes());
    t[9] = 0;
    let sum = t.iter().fold(0u8, |s, b| s.wrapping_add(*b));
    t[9] = sum.wrapping_neg();
    t
}

/// Every check at once: the bytes as given, then sealed as each table.
pub fn all(data: &[u8]) {
    super::spcr(data);
    super::pcct(data);
    super::spcr(&seal(b"SPCR", data));
    super::pcct(&seal(b"PCCT", data));
}
