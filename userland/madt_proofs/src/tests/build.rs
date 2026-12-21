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

//! An MADT in memory: the 36-byte header with its revision and length, the
//! local APIC address and flags, then the structures, each its type, its
//! length and its fields as the ACPI layouts give them.

use alloc::vec::Vec;

pub(super) fn madt(revision: u8, flags: u32, structures: &[Vec<u8>]) -> Vec<u8> {
    let mut t = Vec::from(&b"APIC"[..]);
    t.extend_from_slice(&[0; 4]);
    t.push(revision);
    t.resize(36, 0);
    t.extend_from_slice(&0xFEE0_0000u32.to_le_bytes());
    t.extend_from_slice(&flags.to_le_bytes());
    structures.iter().for_each(|s| t.extend_from_slice(s));
    let len = t.len() as u32;
    t[4..8].copy_from_slice(&len.to_le_bytes());
    t
}

fn structure(kind: u8, fields: &[u8]) -> Vec<u8> {
    let mut s = Vec::from([kind, 2 + fields.len() as u8]);
    s.extend_from_slice(fields);
    s
}

pub(super) fn lapic(uid: u8, id: u8, flags: u32) -> Vec<u8> {
    let mut f = Vec::from([uid, id]);
    f.extend_from_slice(&flags.to_le_bytes());
    structure(0, &f)
}

pub(super) fn x2apic(id: u32, uid: u32, flags: u32) -> Vec<u8> {
    let mut f = Vec::from([0, 0]);
    f.extend_from_slice(&id.to_le_bytes());
    f.extend_from_slice(&flags.to_le_bytes());
    f.extend_from_slice(&uid.to_le_bytes());
    structure(9, &f)
}

pub(super) fn ioapic(id: u8, address: u32, gsi_base: u32) -> Vec<u8> {
    let mut f = Vec::from([id, 0]);
    f.extend_from_slice(&address.to_le_bytes());
    f.extend_from_slice(&gsi_base.to_le_bytes());
    structure(1, &f)
}

pub(super) fn override_(source: u8, gsi: u32, flags: u16) -> Vec<u8> {
    let mut f = Vec::from([0, source]);
    f.extend_from_slice(&gsi.to_le_bytes());
    f.extend_from_slice(&flags.to_le_bytes());
    structure(2, &f)
}

pub(super) fn nmi(processor: u8, flags: u16, lint: u8) -> Vec<u8> {
    let mut f = Vec::from([processor]);
    f.extend_from_slice(&flags.to_le_bytes());
    f.push(lint);
    structure(4, &f)
}

pub(super) fn lapic_override(address: u64) -> Vec<u8> {
    let mut f = Vec::from([0, 0]);
    f.extend_from_slice(&address.to_le_bytes());
    structure(5, &f)
}

pub(super) fn x2apic_nmi(uid: u32, flags: u16, lint: u8) -> Vec<u8> {
    let mut f = Vec::from(flags.to_le_bytes());
    f.extend_from_slice(&uid.to_le_bytes());
    f.extend_from_slice(&[lint, 0, 0, 0]);
    structure(10, &f)
}

/// A structure of `kind` that is `len` bytes, all of it past the header zero.
pub(super) fn other(kind: u8, len: u8) -> Vec<u8> {
    structure(kind, &alloc::vec![0; usize::from(len) - 2])
}
