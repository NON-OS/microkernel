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
//! one read keeps the type its structure names and the base and length at
//! the offsets of that type.

use crate::arch::aarch64::acpi::pcct::{pcct as parse, Pcct, MAX_SUBSPACES};

fn u64_at(s: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(s[at..at + 8].try_into().unwrap())
}

/// The shared memory base and length of a subspace, at the offsets of its
/// type: 8 and 16 for types 0 to 2, 8 and a u32 at 16 for types 3 and 4,
/// 4 and 12 for type 5.
fn window(s: &[u8]) -> (u64, u64) {
    match s[0] {
        3 | 4 => (u64_at(s, 8), u64::from(u32::from_le_bytes(s[16..20].try_into().unwrap()))),
        5 => (u64_at(s, 4), u64_at(s, 12)),
        _ => (u64_at(s, 8), u64_at(s, 16)),
    }
}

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
            assert_eq!((s.base, s.length), window(&t[at..at + n]), "a window read from elsewhere");
        }
        at += n;
    }
    assert!(at >= len || p.subspaces.len() == MAX_SUBSPACES, "bytes left unread");
    Some(p)
}
