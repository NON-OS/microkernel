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

//! A program with a dynamic section is judged by the libraries it needs: a
//! Qt program that only names GTK somewhere, to load it later, wants no GTK
//! caches, and one that needs GTK does.

use crate::gtk_needs::wanted;

const BASE: u64 = 0x40_0000;

/// A 64-bit ELF with one PT_LOAD over the file and a dynamic section needing
/// `libs`, then `tail` bytes after it.
fn elf(libs: &[&[u8]], tail: &[u8]) -> Vec<u8> {
    let (strtab_at, mut strtab, mut offs) = (176u64, vec![0u8], Vec::new());
    for l in libs {
        offs.push(strtab.len() as u64);
        strtab.extend_from_slice(l);
        strtab.push(0);
    }
    let dyn_at = (strtab_at + strtab.len() as u64).next_multiple_of(8);
    let mut entries: Vec<(u64, u64)> = offs.iter().map(|&o| (1, o)).collect();
    entries.extend([(5, BASE + strtab_at), (0, 0)]);
    let total = dyn_at + entries.len() as u64 * 16 + tail.len() as u64;
    let mut b = vec![0u8; 64];
    b[..6].copy_from_slice(b"\x7fELF\x02\x01");
    b[0x20..0x28].copy_from_slice(&64u64.to_le_bytes());
    b[0x36..0x38].copy_from_slice(&56u16.to_le_bytes());
    b[0x38..0x3a].copy_from_slice(&2u16.to_le_bytes());
    for (kind, off, len) in [(1u32, 0, total), (2, dyn_at, entries.len() as u64 * 16)] {
        let mut h = vec![0u8; 56];
        h[..4].copy_from_slice(&kind.to_le_bytes());
        h[8..16].copy_from_slice(&off.to_le_bytes());
        h[16..24].copy_from_slice(&(BASE + off).to_le_bytes());
        h[32..40].copy_from_slice(&len.to_le_bytes());
        b.extend(h);
    }
    b.extend(&strtab);
    b.resize(dyn_at as usize, 0);
    entries.iter().for_each(|e| b.extend(e.0.to_le_bytes().into_iter().chain(e.1.to_le_bytes())));
    b.extend(tail);
    b
}

#[test]
fn a_qt_program_naming_gtk_only_to_load_it_wants_none() {
    let telegram = elf(&[b"libQt6Core.so.6", b"libc.musl-x86_64.so.1"], b"\0libgtk-3.so.0\0");
    assert!(!wanted(&telegram, true));
    assert!(!wanted(&telegram, false));
}

#[test]
fn a_program_needing_gtk_wants_them() {
    assert!(wanted(&elf(&[b"libgtk-3.so.0", b"libc.musl-x86_64.so.1"], b""), false));
    assert!(wanted(&elf(&[b"libmousepad.so.0"], b""), true), "GTK through its own library");
    assert!(!wanted(&elf(&[b"libmousepad.so.0"], b""), false));
}
