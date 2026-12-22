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

//! The data objects a `\_Sx` package is made of, decoded from AML bytes:
//! a PkgLength, an integer constant, and the Package itself, whose first one
//! or two elements carry SLP_TYPa and SLP_TYPb (`sleep_obj`).

use super::sleep_obj::SleepPackage;

const PACKAGE_OP: u8 = 0x12;
const ZERO_OP: u8 = 0x00;
const ONE_OP: u8 = 0x01;
const ONES_OP: u8 = 0xFF;
const BYTE_PREFIX: u8 = 0x0A;
const WORD_PREFIX: u8 = 0x0B;
const DWORD_PREFIX: u8 = 0x0C;
const QWORD_PREFIX: u8 = 0x0E;

/// PkgLength (ACPI 6.5 section 20.2.4): returns (value, bytes used).
pub(super) fn pkg_length(aml: &[u8], at: usize) -> Option<(usize, usize)> {
    let lead = *aml.get(at)?;
    let follow = (lead >> 6) as usize;
    if follow == 0 {
        return Some(((lead & 0x3F) as usize, 1));
    }
    let mut value = (lead & 0x0F) as usize;
    for i in 0..follow {
        let b = *aml.get(at + 1 + i)? as usize;
        value |= b << (4 + 8 * i);
    }
    Some((value, 1 + follow))
}

/// One integer data object: (value, bytes used).
fn integer(aml: &[u8], at: usize) -> Option<(u64, usize)> {
    let op = *aml.get(at)?;
    let le = |n: usize| -> Option<u64> {
        let s = aml.get(at + 1..at + 1 + n)?;
        let mut v = 0u64;
        for (i, b) in s.iter().enumerate() {
            v |= (*b as u64) << (8 * i);
        }
        Some(v)
    };
    match op {
        ZERO_OP => Some((0, 1)),
        ONE_OP => Some((1, 1)),
        ONES_OP => Some((u64::MAX, 1)),
        BYTE_PREFIX => Some((le(1)?, 2)),
        WORD_PREFIX => Some((le(2)?, 3)),
        DWORD_PREFIX => Some((le(4)?, 5)),
        QWORD_PREFIX => Some((le(8)?, 9)),
        _ => None,
    }
}

/// Decode a `Package` that starts at `at` (on the PackageOp byte).
pub(super) fn package(aml: &[u8], at: usize) -> Option<SleepPackage> {
    if *aml.get(at)? != PACKAGE_OP {
        return None;
    }
    let (len, used) = pkg_length(aml, at + 1)?;
    let end = (at + 1).checked_add(len)?;
    if end > aml.len() {
        return None;
    }
    let count = *aml.get(at + 1 + used)? as usize;
    let mut cursor = at + 2 + used;
    let (first, n) = integer(aml, cursor)?;
    cursor += n;
    if cursor > end {
        return None;
    }
    match count {
        0 => None,
        1 => Some(SleepPackage {
            slp_typ_a: (first as u8) & 0x7,
            slp_typ_b: ((first >> 8) as u8) & 0x7,
        }),
        _ => {
            let (second, n) = integer(aml, cursor)?;
            if cursor + n > end {
                return None;
            }
            Some(SleepPackage { slp_typ_a: (first as u8) & 0x7, slp_typ_b: (second as u8) & 0x7 })
        }
    }
}
