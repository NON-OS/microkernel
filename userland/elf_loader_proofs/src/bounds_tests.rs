// NONOS Operating System (AGPL-3.0-or-later)
//! The loader's entry address and RELRO walk (NKA-2026-021): a hostile
//! header is refused with an error, never a panic, and the RELRO walk stays
//! on the image's own pages.

use super::entry::entry_point;
use super::relro::enforce_relro;
use crate::elf::errors::ElfError;
use crate::elf_image::{
    header, ph_count, program, Ph, DATA, PF_R, PF_W, PF_X, PT_GNU_RELRO, PT_LOAD,
};
use crate::memory::addr::VirtAddr;
use crate::memory::paging::types::PagePermissions;
use crate::phys;

const ASID: u32 = 1;
const BASE: u64 = 0x40_0000;
const TEXT: Ph = Ph { p_type: PT_LOAD, flags: PF_R | PF_X, va: 0x4000, memsz: 0x1000 };

fn entry(e_entry: u64, extra: &[Ph]) -> Result<VirtAddr, ElfError> {
    let bytes = program(e_entry, &[], extra);
    let h = header(&bytes);
    entry_point(&bytes, &h, ph_count(&bytes), VirtAddr::new(BASE))
}

fn rw() -> PagePermissions {
    PagePermissions::READ | PagePermissions::WRITE | PagePermissions::USER
}

fn relro(span: &[Ph]) -> Result<(), ElfError> {
    let bytes = program(0, &[], span);
    let h = header(&bytes);
    enforce_relro(&bytes, &h, ph_count(&bytes), VirtAddr::new(BASE), ASID)
}

fn relro_span(va: u64, memsz: u64) -> Ph {
    Ph { p_type: PT_GNU_RELRO, flags: PF_R, va, memsz }
}

#[test]
fn an_entry_that_overflows_the_base_is_an_error_and_not_a_panic() {
    // The published scenario: e_entry = 2^64 - 1, here also inside an
    // executable segment so the overflow itself is what is refused.
    let wide = Ph { p_type: PT_LOAD, flags: PF_R | PF_X, va: u64::MAX - 0x1000, memsz: 0x1000 };
    let r = std::panic::catch_unwind(|| entry(u64::MAX - 1, &[wide]));
    assert_eq!(r.expect("entry_point panicked"), Err(ElfError::AddressOverflow));
    let r = std::panic::catch_unwind(|| entry(u64::MAX, &[TEXT]));
    assert_eq!(r.expect("entry_point panicked"), Err(ElfError::InvalidAddress));
}

#[test]
fn an_entry_outside_every_executable_segment_is_refused() {
    // In the writable data segment, in no segment, and one past the text.
    assert_eq!(entry(DATA + 0x10, &[TEXT]), Err(ElfError::InvalidAddress));
    assert_eq!(entry(0x20_0000, &[TEXT]), Err(ElfError::InvalidAddress));
    assert_eq!(entry(0x5000, &[TEXT]), Err(ElfError::InvalidAddress));
    assert_eq!(entry(0x4000, &[]), Err(ElfError::InvalidAddress));
}

#[test]
fn an_entry_inside_the_text_is_moved_by_the_base() {
    assert_eq!(entry(0x4000, &[TEXT]), Ok(VirtAddr::new(BASE + 0x4000)));
    assert_eq!(entry(0x4fff, &[TEXT]), Ok(VirtAddr::new(BASE + 0x4fff)));
}

#[test]
fn relro_inside_the_writable_segment_drops_write_on_its_pages_only() {
    phys::boot(3);
    phys::map(ASID, BASE + DATA, 0, rw());
    phys::map(ASID, BASE + DATA + 0x1000, 1, rw());
    assert_eq!(relro(&[relro_span(DATA, 0x800)]), Ok(()));
    assert_eq!(phys::perms(ASID, BASE + DATA), Some(PagePermissions::READ | PagePermissions::USER));
    assert_eq!(phys::perms(ASID, BASE + DATA + 0x1000), Some(rw()));
}

#[test]
fn relro_outside_the_image_is_refused_before_any_page_is_touched() {
    // The published scenario's span (2^32 bytes) placed over a page the image
    // does not own, which stands for the stack or a shared inbox.
    let stack = 0x7000_0000;
    phys::boot(2);
    phys::map(ASID, BASE + stack, 1, rw());
    assert_eq!(relro(&[relro_span(stack, 1 << 32)]), Err(ElfError::RelocationFailed));
    assert_eq!(phys::translations(), 0);
    assert_eq!(phys::perms(ASID, BASE + stack), Some(rw()));
}

#[test]
fn relro_that_runs_past_its_segment_or_wraps_is_refused() {
    phys::boot(2);
    phys::map(ASID, BASE + DATA, 0, rw());
    assert_eq!(relro(&[relro_span(DATA, 0x2001)]), Err(ElfError::RelocationFailed));
    assert_eq!(relro(&[relro_span(u64::MAX - 0x10, 0x100)]), Err(ElfError::RelocationFailed));
    assert_eq!(phys::translations(), 0);
}

#[test]
fn a_second_relro_header_is_refused() {
    phys::boot(2);
    phys::map(ASID, BASE + DATA, 0, rw());
    let span = relro_span(DATA, 0x100);
    assert_eq!(relro(&[span, span]), Err(ElfError::RelocationFailed));
}

#[test]
fn relro_rounded_to_the_end_of_its_segments_last_page_is_accepted() {
    // The segment ends 0x10 into its second page; the linker rounded RELRO
    // to that page's end.
    phys::boot(3);
    phys::map(ASID, BASE + DATA, 0, rw());
    phys::map(ASID, BASE + DATA + 0x1000, 1, rw());
    let short = Ph { p_type: PT_LOAD, flags: PF_R | PF_W, va: 0x10_0000, memsz: 0x1010 };
    phys::map(ASID, BASE + 0x10_0000, 2, rw());
    phys::map(ASID, BASE + 0x10_1000, 0, rw());
    assert_eq!(relro(&[short, relro_span(0x10_0000, 0x2000)]), Ok(()));
    assert_eq!(
        phys::perms(ASID, BASE + 0x10_1000),
        Some(PagePermissions::READ | PagePermissions::USER)
    );
    // One byte into the page after the segment's last is not the segment's.
    assert_eq!(relro(&[short, relro_span(0x10_0000, 0x2001)]), Err(ElfError::RelocationFailed));
}
