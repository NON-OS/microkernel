// NONOS Operating System (AGPL-3.0-or-later)
//! The relocation pass of the loader (src/elf/loader/core/relocate.rs), run on
//! the scenario of NKA-2026-020.
//!
//! The two pages of the writable segment are backed by frames 0 and 2. Frame 1,
//! the one physically after the first data frame, is mapped nowhere in the
//! capsule: it stands for the page table the next-fit allocator places
//! there when populate_page takes a data frame and then a table frame
//! (src/elf/loader/core/load_segment/populate_page.rs:42-43). Nothing the
//! capsule asks for may change it.

use super::relocate::apply_relative_relocations;
use crate::elf::errors::ElfError;
use crate::elf_image::{header, image, DATA};
use crate::memory::addr::VirtAddr;
use crate::memory::paging::types::PagePermissions;
use crate::phys;

const ASID: u32 = 7;
const BASE: u64 = 0x40_0000;
/// What the entry stores. A store at page end - 4 puts the high half at the
/// start of the next frame, which is PT[0] in the chain of the finding: a
/// present, writable, user entry for physical page 0x12345.
const VALUE: u64 = 0x1234_5007_dead_beef;
const ADDEND: u64 = VALUE.wrapping_sub(BASE);
const PT: usize = 1;

fn rw() -> PagePermissions {
    PagePermissions::READ | PagePermissions::WRITE | PagePermissions::USER
}

/// The machine of the scenario: data pages on frames 0 and 2, the table
/// frame 1 between them.
fn machine() {
    phys::boot(4);
    phys::map(ASID, BASE + DATA, 0, rw());
    phys::map(ASID, BASE + DATA + 0x1000, 2, rw());
}

fn relocate(relas: &[(u64, u64)]) -> Result<(), ElfError> {
    let bytes = image(relas);
    let h = header(&bytes);
    apply_relative_relocations(&bytes, &h, 3, VirtAddr::new(BASE), ASID)
}

fn word(frame: usize, at: usize) -> u64 {
    u64::from_le_bytes(phys::frame(frame)[at..at + 8].try_into().unwrap())
}

#[test]
fn an_aligned_entry_at_the_end_of_a_page_writes_its_own_frame() {
    machine();
    assert_eq!(relocate(&[(DATA + 0xff8, ADDEND)]), Ok(()));
    assert_eq!(word(0, 0xff8), VALUE);
    assert!(phys::frame(PT).iter().all(|b| *b == 0));
}

#[test]
fn an_entry_that_straddles_a_page_end_leaves_the_next_frame_alone() {
    // The published reproduction: r_offset = page start + 0xffc.
    machine();
    let result = relocate(&[(DATA + 0xffc, ADDEND)]);
    let table = phys::frame(PT);
    assert!(
        table.iter().all(|b| *b == 0),
        "frame after the data frame written: {:02x?}",
        &table[..8]
    );
    assert_eq!(result, Err(ElfError::RelocationFailed));
}

#[test]
fn every_straddling_offset_is_refused_and_writes_nothing() {
    for tail in 0xff9..=0xfff {
        machine();
        let result = relocate(&[(DATA + tail, ADDEND)]);
        for f in 0..4 {
            assert!(phys::frame(f).iter().all(|b| *b == 0), "offset {tail:#x} wrote frame {f}");
        }
        assert_eq!(result, Err(ElfError::RelocationFailed), "offset {tail:#x}");
    }
}

#[test]
fn a_misaligned_entry_inside_a_page_is_refused() {
    machine();
    assert_eq!(relocate(&[(DATA + 0x804, ADDEND)]), Err(ElfError::RelocationFailed));
    assert!(phys::frame(0).iter().all(|b| *b == 0));
}

#[test]
fn an_entry_on_a_page_mapped_read_only_is_refused() {
    // A later read-only PT_LOAD over the same page replaces the writable
    // leaf; the relocation must not write the read-only frame behind it.
    phys::boot(4);
    phys::map(ASID, BASE + DATA, 0, PagePermissions::READ | PagePermissions::USER);
    phys::map(ASID, BASE + DATA + 0x1000, 2, rw());
    assert_eq!(relocate(&[(DATA + 0x10, ADDEND)]), Err(ElfError::RelocationFailed));
    assert!(phys::frame(0).iter().all(|b| *b == 0));
}

#[test]
fn entries_on_both_pages_land_in_their_own_frames() {
    machine();
    assert_eq!(relocate(&[(DATA, 1), (DATA + 0x1ff8, 2)]), Ok(()));
    assert_eq!(word(0, 0), BASE + 1);
    assert_eq!(word(2, 0xff8), BASE + 2);
    assert!(phys::frame(PT).iter().all(|b| *b == 0));
}
