// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The evidence of the stage after the kernel: what the tool appends, read
//! back as the stage reads it, and the objects that carry more refused.
//! `check` reads it the same way once the kernel is admitted (tests/carry.rs).

use nonos_apple_boot_object::carry::{CarryError, HEADER_LEN};
use nonos_apple_boot_object::carry_evidence::MAX_BLOCK;
use nonos_apple_boot_object::{evidence, Refusal};

#[test]
fn the_trailer_and_record_are_read_where_they_were_appended() {
    for after in [0x1000usize, 0x1003] {
        let mut object = vec![0xEE; after];
        evidence::append(&mut object, &[0xA1; 1001], &[0xB2; 97]).unwrap();
        let e = evidence::read(&object, after).unwrap();
        let (t, r) = (e.trailer.unwrap(), e.record.unwrap());
        assert_eq!(t, ((after.next_multiple_of(8) + HEADER_LEN as usize) as u64, 1001));
        assert!(object[t.0 as usize..][..1001].iter().all(|&b| b == 0xA1));
        assert!(object[r.0 as usize..][..97].iter().all(|&b| b == 0xB2));
        assert_eq!((r.0 % 8, r.1, e.end), (0, 97, object.len() as u64));
    }
}

#[test]
fn no_evidence_ends_at_the_kernel() {
    let object = vec![0xEE; 0x1003];
    assert_eq!(evidence::read(&object, 0x1003).unwrap().end, 0x1003);
}

#[test]
fn an_empty_or_oversized_block_is_refused() {
    let bad = Err(Refusal::Carry(CarryError::BadLength));
    assert_eq!(evidence::append(&mut vec![0; 8], &[], &[1]), bad);
    let big = vec![0u8; MAX_BLOCK as usize + 1];
    assert_eq!(evidence::append(&mut vec![0; 8], &[1], &big), bad);
}

#[test]
fn bytes_after_the_evidence_or_a_cut_block_are_refused() {
    let mut object = vec![0xEE; 0x1000];
    evidence::append(&mut object, &[1; 40], &[2; 40]).unwrap();
    let cut = object[..object.len() - 1].to_vec();
    assert_eq!(evidence::read(&cut, 0x1000), Err(Refusal::Carry(CarryError::PastLoaded)));
    object.extend_from_slice(&[0; 24]);
    assert_eq!(evidence::read(&object, 0x1000), Err(Refusal::TrailingBytes));
}
