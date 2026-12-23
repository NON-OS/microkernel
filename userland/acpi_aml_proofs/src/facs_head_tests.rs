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

//! The Global Lock is touched only in a FACS that reads: mapped, on its
//! 64-byte boundary, signed FACS and holding its fixed part. A FACS cut
//! short, declared zero bytes long or signed otherwise is left alone and
//! said on serial.

use crate::facs_head::{facs_head, why, Refused, FACS_LEN, LOCK_AT};

fn head(sig: &[u8; 4], len: u32) -> Option<[u8; 8]> {
    let l = len.to_le_bytes();
    Some([sig[0], sig[1], sig[2], sig[3], l[0], l[1], l[2], l[3]])
}

const AT: u64 = 0x7FF0_0000;

#[test]
fn a_whole_facs_on_its_boundary_reads() {
    assert_eq!(facs_head(AT, head(b"FACS", 64)), Ok(()));
    assert_eq!(facs_head(AT, head(b"FACS", 4096)), Ok(()));
}

#[test]
fn a_facs_cut_short_or_declared_zero_bytes_long_is_left_alone() {
    for len in [0, 8, LOCK_AT as u32 + 4, FACS_LEN - 1] {
        assert_eq!(facs_head(AT, head(b"FACS", len)), Err(Refused::Length), "declared {len}");
    }
}

#[test]
fn another_signature_unmapped_or_off_its_boundary_is_left_alone() {
    assert_eq!(facs_head(AT, head(b"DSDT", 64)), Err(Refused::Signature));
    assert_eq!(facs_head(AT, head(&[0; 4], 0)), Err(Refused::Signature));
    assert_eq!(facs_head(AT, None), Err(Refused::Unmapped));
    for off in [4u64, 16, 32, 63] {
        assert_eq!(facs_head(AT + off, head(b"FACS", 64)), Err(Refused::Unaligned), "+{off}");
    }
}

#[test]
fn the_lock_word_lies_inside_the_fixed_part() {
    assert!(LOCK_AT + 4 <= u64::from(FACS_LEN));
}

#[test]
fn each_refusal_has_its_own_plain_words() {
    let all = [Refused::Unmapped, Refused::Unaligned, Refused::Signature, Refused::Length].map(why);
    for (i, a) in all.iter().enumerate() {
        assert!(!a.is_empty());
        assert!(all[i + 1..].iter().all(|b| b != a));
    }
}
