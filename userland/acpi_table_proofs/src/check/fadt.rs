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

//! The FADT check: the decoder reads nothing past the declared length, and
//! what it returns is the table's.

use crate::arch::x86_64::acpi::hw::fadt_decode::decode_fadt;

/// A FADT is decoded only with its signature and a whole header, the same
/// whatever lies past its declared length, with the checksum, length,
/// revision, SCI and flags the table gives.
pub(super) fn fadt(t: &[u8]) {
    let declared = t.get(4..8).map_or(0, |h| u32::from_le_bytes(h.try_into().unwrap()));
    let len = (declared as usize).min(t.len());
    let Some(f) = decode_fadt(t) else {
        assert!(t.len() < 36 || &t[..4] != b"FACP" || len < 36, "a FADT refused");
        return;
    };
    assert!(&t[..4] == b"FACP" && len >= 36, "a FADT decoded without its header");
    let mut past = t.to_vec();
    past[len..].iter_mut().for_each(|b| *b = !*b);
    assert_eq!(decode_fadt(&past), Some(f), "a field read past the declared length");
    let sum = t[..len].iter().fold(0u8, |a, b| a.wrapping_add(*b));
    assert_eq!((f.checksum_ok, f.length, f.revision), (sum == 0, declared, t[8]));
    let field = |at: usize, n: usize| t.get(at..at + n).filter(|_| at + n <= len);
    let sci = field(46, 2).map_or(0, |b| u16::from_le_bytes(b.try_into().unwrap()));
    let flags = field(112, 4).map_or(0, |b| u32::from_le_bytes(b.try_into().unwrap()));
    assert_eq!((f.sci_int, f.flags), (sci, flags), "an SCI or flags read from elsewhere");
}
