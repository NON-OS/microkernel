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

//! The kernel ACPI parsers read MCFG, HPET and every other table that goes
//! through `raw_table::bytes` only once the table check holds, and the MADT
//! is checked and its mismatch logged. MCFG and HPET were read with no
//! checksum at all.

use super::table_check::{verify, TableError};

const RAW: &str = include_str!("../../../../src/arch/x86_64/acpi/parser/other/raw_table.rs");
const MADT: &str = include_str!("../../../../src/arch/x86_64/acpi/parser/madt/parse.rs");

fn mcfg(len: usize) -> Vec<u8> {
    let mut t = vec![0u8; len];
    t[..4].copy_from_slice(b"MCFG");
    t[4..8].copy_from_slice(&(len as u32).to_le_bytes());
    t[44..52].copy_from_slice(&0xE000_0000u64.to_le_bytes());
    t[55] = 0xFF;
    let sum = t.iter().fold(0u8, |a, &b| a.wrapping_add(b));
    t[9] = 0u8.wrapping_sub(sum);
    t
}

#[test]
fn a_table_whose_bytes_sum_to_zero_passes_and_one_byte_off_is_refused() {
    let t = mcfg(60);
    assert_eq!(verify(&t, *b"MCFG"), Ok(()));
    let mut bad = t.clone();
    bad[44] ^= 1;
    assert_eq!(verify(&bad, *b"MCFG"), Err(TableError::Checksum));
    assert_eq!(verify(&t[..59], *b"MCFG"), Err(TableError::Length));
    assert_eq!(verify(&t, *b"HPET"), Err(TableError::Signature));
}

#[test]
fn raw_table_hands_out_no_byte_the_check_has_not_passed() {
    let body = &RAW[RAW.find("pub(super) fn bytes(").unwrap()..];
    let check = body.find("verify_table(table, *sig)").expect("raw_table no longer checks");
    let handed = body.find("Ok(()) => Some(table)").expect("bytes reach a parser another way");
    assert!(check < handed);
    assert_eq!(body.matches("Some(").count(), 1, "a second path returns bytes");
    assert!(body.contains("Err(e) => {") && body.contains("None"));
}

#[test]
fn the_madt_sum_is_checked_and_a_mismatch_is_logged() {
    let body = &MADT[MADT.find("pub fn parse_madt(").unwrap()..];
    let check = body.find("verify_table(table, *b\"APIC\")").expect("MADT not checked");
    let walk = body.find("for s in structures(table)").unwrap();
    assert!(check < walk, "the check comes after the walk");
    assert!(body[check..walk].contains("log_warn!"));
}
