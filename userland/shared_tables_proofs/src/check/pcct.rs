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

//! The PCCT parser: a table it reads passed the header check, its subspaces
//! tile the table from offset 48 in the order they are written, and each
//! one read keeps the type its structure names.

use crate::arch::aarch64::acpi::pcct::{pcct as parse, Pcct, MAX_SUBSPACES};

/// Parse `t` as a PCCT and hold what comes back to the table.
pub fn pcct(t: &[u8]) -> Option<Pcct> {
    let p = parse(t).ok()?;
    let len = u32::from_le_bytes(t[4..8].try_into().unwrap()) as usize;
    assert_eq!(&t[..4], b"PCCT", "read without its signature");
    assert!(len <= t.len(), "read past the bytes held");
    let t = &t[..len];
    assert_eq!(t.iter().fold(0u8, |a, b| a.wrapping_add(*b)), 0, "read with a bad sum");
    assert!(len >= 40, "flags read past the table");
    assert_eq!(p.interrupt_completion, t[36] & 1 != 0);
    assert!(p.subspaces.len() <= MAX_SUBSPACES, "more subspaces than identifiers");
    let mut at = 48;
    for s in &p.subspaces {
        let n = usize::from(t[at + 1]);
        assert!(n >= 2 && at + n <= len, "a subspace past the table");
        if let Some(s) = s {
            assert_eq!(s.kind, t[at], "a subspace read as another type");
            assert!(s.kind <= 5, "a subspace of a type with no layout");
        }
        at += n;
    }
    assert!(at >= len || p.subspaces.len() == MAX_SUBSPACES, "bytes left unread");
    Some(p)
}
