// NONOS Operating System (AGPL-3.0-or-later)
//! How much memory one image may ask for (NKA-2026-084): the image of the audit,
//! one PT_LOAD with no file bytes and a p_memsz of 2^40, refused before any
//! frame is taken, and an image that would eat into the frame reserve
//! refused the same way. One that fits loads.

use super::image_pages::{image_admitted, FRAME_RESERVE, IMAGE_PAGES_MAX};
use super::map_image::map_image;
use crate::elf::errors::ElfError;
use crate::elf_image::{header, ph_count, program, Ph, PF_R, PF_W, PT_LOAD};
use crate::memory::addr::VirtAddr;
use crate::phys;

const ASID: u32 = 6;

fn load(memsz: u64) -> Result<(), ElfError> {
    let bytes = program(0, &[], &[Ph { p_type: PT_LOAD, flags: PF_R | PF_W, va: 0x10_0000, memsz }]);
    let h = header(&bytes);
    map_image(&bytes, &h, ph_count(&bytes), VirtAddr::new(0x40_0000), ASID)
}

#[test]
fn the_audits_terabyte_segment_is_refused_before_any_frame() {
    phys::boot(8);
    assert_eq!(load(1 << 40), Err(ElfError::MemoryAllocationFailed));
    assert_eq!(phys::in_use(), 0);
}

#[test]
fn an_image_that_would_eat_the_reserve_is_refused_and_one_that_fits_loads() {
    // The 8 free frames of the model and the rest of those of the machine: with exactly
    // the reserve free in all, no page of any image may be taken.
    phys::boot(8);
    phys::set_free_beyond(FRAME_RESERVE as usize - 8);
    assert_eq!(load(0x2000), Err(ElfError::MemoryAllocationFailed));
    assert_eq!(phys::in_use(), 0);
    phys::boot(8);
    phys::set_free_beyond(FRAME_RESERVE as usize);
    assert_eq!(load(0x2000), Ok(()), "the reserve and 8 frames to spare");
}

#[test]
fn the_rule_at_its_edges() {
    let roomy = u64::MAX;
    assert!(image_admitted(IMAGE_PAGES_MAX, roomy));
    assert!(!image_admitted(IMAGE_PAGES_MAX + 1, roomy));
    assert!(image_admitted(0, FRAME_RESERVE));
    assert!(!image_admitted(1, FRAME_RESERVE));
    assert!(!image_admitted(u64::MAX, u64::MAX), "no overflow");
}
