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

//! The MADT walk and the MCFG windows: what a table declares is read, what
//! runs past it or names nothing is not.

use super::build::{le64, table};
use crate::arch::x86_64::acpi::parser::madt::walk::structures;
use crate::arch::x86_64::acpi::parser::other::mcfg_decode::{windows, Window};
use crate::check;

#[test]
fn the_madt_walk_reads_each_structure_by_its_length() {
    let mut body = [0u8; 8].to_vec();
    body.extend_from_slice(&[0, 8, 1, 2, 1, 0, 0, 0]);
    body.extend_from_slice(&[1, 12, 2, 0, 0, 0, 0xC0, 0xFE, 0, 0, 0, 0]);
    let t = table(b"APIC", &body);
    let lens: alloc::vec::Vec<usize> = structures(&t).map(<[u8]>::len).collect();
    assert_eq!(lens, [8, 12]);
    check::madt(&t);
}

#[test]
fn the_madt_walk_stops_at_a_structure_past_the_table_or_too_short() {
    let mut body = [0u8; 8].to_vec();
    body.extend_from_slice(&[0, 8, 1, 2, 1, 0, 0, 0, 1, 40]);
    assert_eq!(structures(&table(b"APIC", &body)).count(), 1);
    let mut short = [0u8; 8].to_vec();
    short.extend_from_slice(&[0, 1, 0, 0]);
    assert_eq!(structures(&table(b"APIC", &short)).count(), 0);
}

#[test]
fn the_madt_walk_believes_the_declared_length_not_the_bytes() {
    let mut body = [0u8; 8].to_vec();
    body.extend_from_slice(&[0, 8, 1, 2, 1, 0, 0, 0]);
    let mut t = table(b"APIC", &body);
    t[4..8].copy_from_slice(&44u32.to_le_bytes());
    assert_eq!(structures(&t).count(), 0);
}

fn window(base: u64, segment: u16, start: u8, end: u8) -> [u8; 16] {
    let mut w = [0u8; 16];
    w[..8].copy_from_slice(&le64(base));
    w[8..10].copy_from_slice(&segment.to_le_bytes());
    (w[10], w[11]) = (start, end);
    w
}

#[test]
fn mcfg_keeps_each_window_and_skips_a_zero_base_or_inverted_range() {
    let mut body = [0u8; 8].to_vec();
    for w in [window(0xE000_0000, 0, 0, 255), window(0, 1, 0, 1), window(0xF000_0000, 2, 9, 3)] {
        body.extend_from_slice(&w);
    }
    let t = table(b"MCFG", &body);
    let want = Window { base: 0xE000_0000, segment: 0, start_bus: 0, end_bus: 255 };
    assert_eq!(windows(&t), [want]);
    check::mcfg(&t);
}

#[test]
fn mcfg_reads_no_window_past_its_declared_length() {
    let mut body = [0u8; 8].to_vec();
    body.extend_from_slice(&window(0xE000_0000, 0, 0, 255));
    let mut t = table(b"MCFG", &body);
    t[4..8].copy_from_slice(&(44 + 15u32).to_le_bytes());
    assert!(windows(&t).is_empty());
}
