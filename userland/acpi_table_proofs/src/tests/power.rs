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

//! The power and timer tables: the HPET block, the LPIT idle states and the
//! WDAT watchdog instructions, each read as far as its table holds.

use super::build::{le16, le32, le64, table};
use crate::arch::x86_64::acpi::parser::other::hpet_decode::hpet_base;
use crate::arch::x86_64::acpi::parser::other::lpit_entry::states;
use crate::arch::x86_64::acpi::parser::other::wdat_entry::wdat;
use crate::check;

fn hpet(space: u8, base: u64) -> alloc::vec::Vec<u8> {
    let mut body = [0u8; 20];
    body[4] = space;
    body[8..16].copy_from_slice(&le64(base));
    table(b"HPET", &body)
}

#[test]
fn hpet_reads_a_block_in_memory_and_refuses_any_other_space() {
    assert_eq!(hpet_base(&hpet(0, 0xFED0_0000)), Some(0xFED0_0000));
    assert_eq!(hpet_base(&hpet(1, 0xFED0_0000)), None);
    assert_eq!(hpet_base(&hpet(0, 0)), None);
    let short = hpet(0, 0xFED0_0000);
    assert_eq!(hpet_base(&short[..55]), None);
    check::hpet(&short);
}

fn lpit_state(id: u16, flags: u32, address: u64) -> [u8; 56] {
    let mut s = [0u8; 56];
    s[4..8].copy_from_slice(&le32(56));
    s[8..10].copy_from_slice(&le16(id));
    s[12..16].copy_from_slice(&le32(flags));
    s[28..32].copy_from_slice(&le32(30_000));
    s[32..36].copy_from_slice(&le32(3_000));
    s[40..48].copy_from_slice(&le64(address));
    s
}

#[test]
fn lpit_reads_each_native_state_and_its_counter() {
    let mut body = lpit_state(1, 0, 0xFE00_0000).to_vec();
    body.extend_from_slice(&lpit_state(2, 1 | 2, 0xFE00_0008));
    let t = table(b"LPIT", &body);
    check::all(&t);
    let s = states(&t);
    assert_eq!(s.len(), 2);
    assert!(!s[0].disabled && s[0].counter.map(|c| c.address) == Some(0xFE00_0000));
    assert!(s[1].disabled && s[1].counter.is_none());
}

#[test]
fn lpit_passes_over_a_structure_of_another_type() {
    let mut other = lpit_state(9, 0, 0xFE00_0010);
    other[0] = 1;
    let body = [lpit_state(1, 0, 0).as_slice(), &other, &lpit_state(2, 0, 0)].concat();
    let t = table(b"LPIT", &body);
    check::all(&t);
    let ids: alloc::vec::Vec<_> = states(&t).iter().map(|s| s.id).collect();
    assert_eq!(ids, [1, 2]);
}

#[test]
fn lpit_stops_at_a_state_past_the_table() {
    let mut body = lpit_state(1, 0, 0).to_vec();
    body.truncate(40);
    assert!(states(&table(b"LPIT", &body)).is_empty());
}

fn wdat_table(count: u32, instructions: &[[u8; 24]]) -> alloc::vec::Vec<u8> {
    let mut body = [0u8; 32];
    body[28..32].copy_from_slice(&le32(count));
    let mut body = body.to_vec();
    instructions.iter().for_each(|i| body.extend_from_slice(i));
    table(b"WDAT", &body)
}

fn instruction(kind: u8, space: u8) -> [u8; 24] {
    let mut e = [0u8; 24];
    (e[0], e[1], e[4]) = (1, kind, space);
    e[8..16].copy_from_slice(&le64(0x400));
    e
}

#[test]
fn wdat_counts_an_unknown_kind_or_space_as_malformed() {
    let t = wdat_table(3, &[instruction(2, 1), instruction(9, 1), instruction(0, 3)]);
    let w = wdat_entry(&t);
    assert_eq!((w.entries.len(), w.malformed), (1, 2));
    check::bounded(&t);
}

#[test]
fn wdat_reads_no_more_than_it_counts_or_holds_and_needs_its_header() {
    let w = wdat_entry(&wdat_table(5, &[instruction(2, 1)]));
    assert_eq!((w.entries.len(), w.malformed), (1, 0));
    assert_eq!(wdat(&[0u8; 67]), None);
}

fn wdat_entry(t: &[u8]) -> crate::arch::x86_64::acpi::parser::other::wdat_entry::Wdat {
    wdat(t).expect("a table with its header")
}
