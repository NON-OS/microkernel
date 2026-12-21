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
//! check, and the header check every table a parser reads has passed.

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

/// The table a parser read: it carries `sig`, its length is no more than
/// the bytes held, and it sums to zero. Returns it cut to that length.
pub fn header<'a>(sig: &[u8; 4], t: &'a [u8]) -> &'a [u8] {
    assert_eq!(&t[..4], sig, "read without its signature");
    let len = u32::from_le_bytes(t[4..8].try_into().unwrap()) as usize;
    assert!((HEADER..=t.len()).contains(&len), "read past the bytes held");
    let t = &t[..len];
    assert_eq!(t.iter().fold(0u8, |a, b| a.wrapping_add(*b)), 0, "read with a bad sum");
    t
}

/// Every check at once: the bytes as given, then sealed as each table; the
/// SPCR parser, which DBG2 shares its register reader with, is only run.
pub fn all(data: &[u8]) {
    let _ = crate::arch::aarch64::acpi::spcr::spcr(&seal(b"SPCR", data));
    super::dbg2(data);
    super::gtdt(data);
    super::madt(data);
    super::pptt(data);
    super::dbg2(&seal(b"DBG2", data));
    super::gtdt(&seal(b"GTDT", data));
    super::madt(&seal(b"APIC", data));
    super::pptt(&seal(b"PPTT", data));
}
