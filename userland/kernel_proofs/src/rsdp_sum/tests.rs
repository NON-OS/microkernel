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

//! `validate_extended_checksum` against the definition it implements: the
//! 36 bytes of the table, as laid out in memory, sum to zero modulo 256, and
//! the length field is 36.

use super::rsdp_base::Rsdp;
use super::rsdp_extended::RsdpExtended;

fn at<const N: usize>(b: &[u8; 36], from: usize) -> [u8; N] {
    let mut out = [0u8; N];
    out.copy_from_slice(&b[from..from + N]);
    out
}

/// The table the 36 bytes encode, field by field, little-endian.
fn table(b: &[u8; 36]) -> RsdpExtended {
    let base = Rsdp {
        signature: at(b, 0),
        checksum: b[8],
        oem_id: at(b, 9),
        revision: b[15],
        rsdt_address: u32::from_le_bytes(at(b, 16)),
    };
    RsdpExtended {
        base,
        length: u32::from_le_bytes(at(b, 20)),
        xsdt_address: u64::from_le_bytes(at(b, 24)),
        extended_checksum: b[32],
        reserved: at(b, 33),
    }
}

fn reference(b: &[u8; 36]) -> bool {
    u32::from_le_bytes(at(b, 20)) == 36 && b.iter().fold(0u8, |s, x| s.wrapping_add(*x)) == 0
}

/// Seeded bytes; half with the length set to 36 and the checksum byte fixed
/// so the sum is zero, half left as drawn or off by one.
fn sample(seed: &mut u64) -> [u8; 36] {
    let mut b = [0u8; 36];
    for x in b.iter_mut() {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        *x = (*seed >> 33) as u8;
    }
    if *seed >> 41 & 1 == 0 {
        b[20..24].copy_from_slice(&36u32.to_le_bytes());
        b[32] = 0;
        let s = b.iter().fold(0u8, |s, x| s.wrapping_add(*x));
        b[32] = 0u8.wrapping_sub(s).wrapping_add((*seed >> 40 & 1) as u8);
    }
    b
}

#[test]
fn extended_checksum_is_the_byte_sum_of_the_table() {
    assert_eq!(core::mem::size_of::<RsdpExtended>(), 36);
    let (mut seed, mut accepted) = (7u64, 0);
    for _ in 0..200_000 {
        let b = sample(&mut seed);
        let t = table(&b);
        assert_eq!(t.validate_extended_checksum(), reference(&b), "{b:02x?}");
        accepted += reference(&b) as u32;
    }
    assert!(accepted > 1_000, "{accepted}");
}

#[test]
fn a_wrong_length_or_sum_is_refused() {
    let mut b = [0u8; 36];
    b[20..24].copy_from_slice(&36u32.to_le_bytes());
    b[32] = 0u8.wrapping_sub(36);
    assert!(table(&b).validate_extended_checksum());
    b[32] = b[32].wrapping_add(1);
    assert!(!table(&b).validate_extended_checksum());
    b[32] = b[32].wrapping_sub(1);
    b[20] = 20;
    b[32] = b[32].wrapping_add(16);
    assert!(!table(&b).validate_extended_checksum());
}
