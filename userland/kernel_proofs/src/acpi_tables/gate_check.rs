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
//! What the gate a firmware table passes before it reaches the ACPI capsule
//! (src/hardware/broker/acpi/table_check.rs) does with any bytes, honest or
//! hostile: a table cut short, one with bytes past its length, one whose
//! length lies, one with another name, one that does not sum to zero. It
//! never panics, and so never reads past the bytes it was handed; it takes
//! a table only when it is whole; one byte off any table it took is refused,
//! and for the reason the order of the checks gives. The count of entries
//! after a header (src/arch/x86_64/acpi/tables/sdt/entry_count.rs) never
//! runs past the bytes either. Shared by the fuzz target `acpi_table_gate`
//! and by the test over its seeds.

use super::entry_count::sdt_entry_count;
use super::table_check::{declared_length, verify, TableError, FACS_HEADER, HEADER, MAX_TABLE};

fn sum(b: &[u8]) -> u8 {
    b.iter().fold(0u8, |a, &x| a.wrapping_add(x))
}

fn length_field(b: &[u8]) -> Option<usize> {
    let f = b.get(4..8)?;
    Some(u32::from_le_bytes([f[0], f[1], f[2], f[3]]) as usize)
}

/// The refusal the order of the checks gives for `b` under `sig`, or none.
fn expected(b: &[u8], sig: [u8; 4]) -> Result<(), TableError> {
    let min = if sig == *b"FACS" { FACS_HEADER } else { HEADER };
    let len = length_field(b).ok_or(TableError::Length)?;
    if b[..4] != sig {
        return Err(TableError::Signature);
    }
    if len < min || len > MAX_TABLE || len != b.len() {
        return Err(TableError::Length);
    }
    if sig != *b"FACS" && sum(b) != 0 {
        return Err(TableError::Checksum);
    }
    Ok(())
}

/// `b` under `sig`: the gate's answer is the one its rule gives, a table it
/// took is whole, and cut short, grown or with one byte changed it is not.
fn one(b: &[u8], sig: [u8; 4]) {
    let got = verify(b, sig);
    assert_eq!(got, expected(b, sig), "{} bytes as {:?}", b.len(), sig);
    match declared_length(b, sig) {
        Ok(len) => {
            let min = if sig == *b"FACS" { FACS_HEADER } else { HEADER };
            assert!(b.len() >= FACS_HEADER && b[..4] == sig, "a length read off no header");
            assert!((min..=MAX_TABLE).contains(&len), "a length past its bounds: {len}");
        }
        Err(e) => assert!(matches!(e, TableError::Length | TableError::Signature)),
    }
    let n = sdt_entry_count(b.len(), HEADER, 8);
    assert!(HEADER + n * 8 <= b.len().max(HEADER), "entries past the table");
    if got.is_err() {
        return;
    }
    assert!(b.len() >= FACS_HEADER && b.len() <= MAX_TABLE);
    assert!(verify(&b[..b.len() - 1], sig).is_err(), "taken cut short");
    let mut grown = b.to_vec();
    grown.push(0);
    assert_eq!(verify(&grown, sig), Err(TableError::Length), "taken with a byte past it");
    if sig == *b"FACS" {
        return;
    }
    for i in [0, 4, 9, b.len() / 2, b.len() - 1] {
        let mut bad = b.to_vec();
        bad[i] ^= 0x5A;
        assert!(verify(&bad, sig).is_err(), "taken with byte {i} changed");
    }
}

/// `b` made whole under its own name: the length field set to its length
/// and the checksum byte fixed, so the paths past the checks are reached.
fn repaired(b: &[u8]) -> Option<Vec<u8>> {
    if b.len() < HEADER || b.len() > MAX_TABLE {
        return None;
    }
    let mut t = b.to_vec();
    let len = t.len() as u32;
    t[4..8].copy_from_slice(&len.to_le_bytes());
    t[9] = 0;
    t[9] = 0u8.wrapping_sub(sum(&t));
    Some(t)
}

pub fn check(data: &[u8]) {
    let own = data.get(..4).map(|s| [s[0], s[1], s[2], s[3]]);
    for sig in own.into_iter().chain([*b"DSDT", *b"SSDT", *b"FACS", *b"APIC"]) {
        one(data, sig);
    }
    if let (Some(t), Some(sig)) = (repaired(data), own) {
        assert_eq!(
            verify(&t, sig),
            if sig == *b"FACS" && t.len() < FACS_HEADER { Err(TableError::Length) } else { Ok(()) }
        );
        one(&t, sig);
    }
}
