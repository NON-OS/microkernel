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
//! checksum at all; SRAT, SLIT, LPIT, WDAT and HMAT were dropped without a
//! word when cut short or declared zero bytes long.

use super::table_check::{verify, TableError};

const RAW: &str = include_str!("../../../../src/arch/x86_64/acpi/parser/other/raw_table.rs");
const MADT: &str = include_str!("../../../../src/arch/x86_64/acpi/parser/madt/parse.rs");

/// Each loader after the MADT, with the signature it asks for.
const LOADERS: [(&str, &str); 10] = [
    ("MCFG", include_str!("../../../../src/arch/x86_64/acpi/parser/other/mcfg.rs")),
    ("HPET", include_str!("../../../../src/arch/x86_64/acpi/parser/other/hpet.rs")),
    ("SRAT", include_str!("../../../../src/arch/x86_64/acpi/parser/other/srat.rs")),
    ("SLIT", include_str!("../../../../src/arch/x86_64/acpi/parser/other/numa_extra.rs")),
    ("HMAT", include_str!("../../../../src/arch/x86_64/acpi/parser/other/hmat_load.rs")),
    ("LPIT", include_str!("../../../../src/arch/x86_64/acpi/parser/other/lpit_load.rs")),
    ("WDAT", include_str!("../../../../src/arch/x86_64/acpi/parser/other/wdat_load.rs")),
    ("SPCR", include_str!("../../../../src/arch/x86_64/acpi/parser/other/serial_console_load.rs")),
    ("PCCT", include_str!("../../../../src/arch/x86_64/acpi/parser/other/pcct_load.rs")),
    ("SDEV", include_str!("../../../../src/arch/x86_64/acpi/parser/other/sdev_load.rs")),
];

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

#[test]
fn every_loader_after_the_madt_takes_its_bytes_from_the_check() {
    for (sig, src) in LOADERS {
        assert!(
            src.contains(&format!("bytes(registry, b\"{sig}\")")),
            "{sig} not read through the check"
        );
        assert!(
            !src.contains("validate_checksum") && !src.contains("unsafe"),
            "{sig} maps its own bytes"
        );
    }
}

#[test]
fn a_table_cut_short_or_declared_zero_bytes_long_is_refused_by_length() {
    for (sig, _) in LOADERS {
        let sig: [u8; 4] = sig.as_bytes().try_into().unwrap();
        let mut t = mcfg(60);
        t[..4].copy_from_slice(&sig);
        let sum = t.iter().fold(0u8, |a, &b| a.wrapping_add(b));
        t[9] = t[9].wrapping_sub(sum);
        assert_eq!(verify(&t, sig), Ok(()));
        for cut in 0..t.len() {
            assert_eq!(verify(&t[..cut], sig), Err(TableError::Length), "cut to {cut}");
        }
        let mut zero = t.clone();
        zero[4..8].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(verify(&zero, sig), Err(TableError::Length), "declared zero bytes");
        assert_eq!(verify(&zero[..0], sig), Err(TableError::Length), "no bytes");
    }
}

#[test]
fn a_refused_or_unmapped_table_is_said_on_serial() {
    let body = &RAW[RAW.find("pub(super) fn bytes(").unwrap()..];
    assert!(body.contains("refused, not read: {}\", name(sig), said(TableError::Unmapped))"));
    assert!(body.contains("refused, not read: {}\", name(sig), said(e))"));
}

#[test]
fn every_refusal_is_said_in_its_own_plain_words() {
    let body = &RAW[RAW.find("fn said(").unwrap()..RAW.find("fn name(").unwrap()];
    let all = [
        TableError::Absent,
        TableError::Unmapped,
        TableError::Memory,
        TableError::Length,
        TableError::Signature,
        TableError::Checksum,
    ];
    let mut words = Vec::new();
    for e in all {
        let arm = format!("TableError::{:?} => \"", e);
        let at = body.find(&arm).unwrap_or_else(|| panic!("{e:?} has no words")) + arm.len();
        let w = &body[at..at + body[at..].find('"').unwrap()];
        assert!(!w.is_empty() && !words.contains(&w), "{e:?}: {w}");
        words.push(w);
    }
}

/// A table's slice reaches no further than the cap, whatever length its
/// header claims: a header saying 4 GiB is read as the cap's bytes and then
/// refused by the check for a length that does not match.
#[test]
fn a_table_is_read_no_further_than_the_cap_whatever_its_header_claims() {
    let body = &RAW[RAW.find("pub(super) fn bytes(").unwrap()..RAW.find("fn said(").unwrap()];
    let cap = body.find(".min(MAX_TABLE_BYTES)").expect("the header's length is capped");
    let slice = body.find("from_raw_parts(addr as *const u8, len)").expect("the slice");
    assert!(cap < slice, "capped before the slice is made");
}
