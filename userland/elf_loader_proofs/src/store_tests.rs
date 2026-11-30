// NONOS Operating System (AGPL-3.0-or-later)
//! `asid_store` on its own: every store stays inside the frames the address
//! space maps at the pages it names.

use crate::memory::asid_store::{fill_frame, store_in_asid, store_word_in_asid, StoreError};
use crate::memory::paging::types::PagePermissions;
use crate::phys;

const ASID: u32 = 3;
const VA: u64 = 0x7000_0000;

fn rw() -> PagePermissions {
    PagePermissions::READ | PagePermissions::WRITE | PagePermissions::USER
}

/// Two virtually adjacent pages on frames 0 and 2; frame 1 between them is
/// mapped nowhere, frame 3 belongs to another space.
fn machine() {
    phys::boot(4);
    phys::map(ASID, VA, 0, rw());
    phys::map(ASID, VA + 0x1000, 2, rw());
    phys::map(ASID + 1, VA, 3, rw());
}

fn zero(frame: usize) -> bool {
    phys::frame(frame).iter().all(|b| *b == 0)
}

#[test]
fn a_span_across_a_page_end_is_split_between_the_two_frames() {
    machine();
    let bytes: Vec<u8> = (1..=16).collect();
    assert_eq!(store_in_asid(ASID, VA + 0xff8, &bytes), Ok(()));
    assert_eq!(&phys::frame(0)[0xff8..], &bytes[..8]);
    assert_eq!(&phys::frame(2)[..8], &bytes[8..]);
    assert!(zero(1) && zero(3));
}

#[test]
fn every_offset_and_length_up_to_two_pages_lands_where_the_pages_say() {
    for offset in (0..0x1000u64).step_by(61).chain(0xff0..0x1000) {
        for len in [1usize, 7, 8, 9, 0x1000 - offset as usize, 0x1000, 0x1fff - offset as usize] {
            machine();
            let bytes: Vec<u8> = (0..len).map(|i| (i % 251) as u8 + 1).collect();
            assert_eq!(store_in_asid(ASID, VA + offset, &bytes), Ok(()), "{offset:#x}+{len}");
            let mut seen = phys::frame(0)[offset as usize..].to_vec();
            seen.extend_from_slice(&phys::frame(2));
            assert_eq!(&seen[..len], &bytes[..], "{offset:#x}+{len}");
            assert!(zero(1) && zero(3), "{offset:#x}+{len} left its frames");
        }
    }
}

#[test]
fn an_unmapped_page_refuses_the_store_and_its_frame_is_untouched() {
    phys::boot(3);
    phys::map(ASID, VA, 0, rw());
    assert_eq!(store_in_asid(ASID, VA + 0x1000, &[1]), Err(StoreError::Unmapped));
    assert_eq!(store_in_asid(ASID, VA + 0xffc, &[1; 8]), Err(StoreError::Unmapped));
    assert!(zero(1) && zero(2));
}

#[test]
fn a_page_without_user_and_write_refuses_the_store() {
    phys::boot(2);
    phys::map(ASID, VA, 0, PagePermissions::READ | PagePermissions::USER);
    phys::map(ASID, VA + 0x1000, 1, PagePermissions::READ | PagePermissions::WRITE);
    assert_eq!(store_in_asid(ASID, VA, &[1]), Err(StoreError::NotWritable));
    assert_eq!(store_in_asid(ASID, VA + 0x1000, &[1]), Err(StoreError::NotWritable));
    assert!(zero(0) && zero(1));
}

#[test]
fn a_word_store_is_refused_off_alignment_and_written_whole_on_it() {
    machine();
    for va in (VA + 0xff9)..(VA + 0x1000) {
        assert_eq!(store_word_in_asid(ASID, va, u64::MAX), Err(StoreError::Misaligned));
    }
    assert_eq!(store_word_in_asid(ASID, VA + 0x1004, u64::MAX), Err(StoreError::Misaligned));
    assert!(zero(0) && zero(1) && zero(2));
    assert_eq!(store_word_in_asid(ASID, VA + 0xff8, 0x0102_0304_0506_0708), Ok(()));
    assert_eq!(&phys::frame(0)[0xff8..], &0x0102_0304_0506_0708u64.to_ne_bytes());
    assert!(zero(1));
}

#[test]
fn a_span_whose_end_overflows_is_refused() {
    machine();
    assert_eq!(store_in_asid(ASID, u64::MAX - 2, &[1; 8]), Err(StoreError::Overflow));
}

#[test]
fn fill_frame_zeroes_the_frame_and_refuses_bytes_past_its_end() {
    phys::boot(3);
    let f = phys::frame_addr(1);
    assert_eq!(fill_frame(f, 0xffc, &[9; 5]), Err(StoreError::CrossesPage));
    assert!(zero(0) && zero(1) && zero(2));
    assert_eq!(fill_frame(f, 0xffc, &[9; 4]), Ok(()));
    assert_eq!(&phys::frame(1)[0xffc..], &[9; 4]);
    assert!(zero(0) && zero(2));
}

#[test]
fn fill_frame_refuses_an_unaligned_frame() {
    phys::boot(2);
    let f = crate::memory::addr::PhysAddr::new(phys::frame_addr(0).as_u64() + 8);
    assert_eq!(fill_frame(f, 0, &[1]), Err(StoreError::BadFrame));
    assert!(zero(0) && zero(1));
}

#[test]
fn a_store_into_a_space_already_taken_down_finds_nothing_and_writes_nothing() {
    // A kill tears the half-built process down: its space leaves the manager
    // under the lock before any of its frames is freed, so a store that walks
    // under that lock finds no page and touches no frame.
    machine();
    phys::take(ASID);
    assert_eq!(store_in_asid(ASID, VA + 0x10, &[7; 8]), Err(StoreError::Unmapped));
    assert!(zero(0) && zero(1) && zero(2) && zero(3));
}
