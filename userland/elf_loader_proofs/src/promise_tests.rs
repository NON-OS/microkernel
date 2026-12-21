// NONOS Operating System (AGPL-3.0-or-later)
//! The promise of a load (src/memory/frame_alloc/manager/promise.rs): every
//! page frame of an image comes off the promise `map_image` takes, the
//! frames it leaves are given back on every path, and a load that the free
//! count admits is still refused when another promise holds the frames it
//! would need (ADR 0004, alloc page, item 2).

use super::image_pages::FRAME_RESERVE;
use super::map_image::map_image;
use crate::elf::errors::ElfError;
use crate::elf_image::{header, ph_count, program, Ph, PF_R, PT_LOAD};
use crate::memory::addr::VirtAddr;
use crate::phys::{self, FramePromise};

const ASID: u32 = 4;
const BASE: u64 = 0x40_0000;
const RESERVE: usize = FRAME_RESERVE as usize;

/// An image of one PT_LOAD of `pages` pages, placed clear of the fixture.
fn image(pages: u64) -> Vec<u8> {
    let p = Ph { p_type: PT_LOAD, flags: PF_R, va: 0x10_0000, memsz: pages * 0x1000 };
    program(0, &[], &[p])
}

fn load(bytes: &[u8]) -> Result<(), ElfError> {
    map_image(bytes, &header(bytes), ph_count(bytes), VirtAddr::new(BASE), ASID)
}

#[test]
fn every_page_frame_comes_off_the_promise_and_none_is_left_promised() {
    phys::boot(16);
    phys::set_free_beyond(RESERVE);
    assert_eq!(load(&image(8)), Ok(()));
    assert_eq!(phys::promised(), 0);
    assert_eq!(phys::orphans(), 0);
}

#[test]
fn a_load_that_fails_midway_gives_back_what_it_did_not_take() {
    // The free count holds frames the model has not: the promise is
    // admitted, and the take after the last model frame fails.
    phys::boot(4);
    phys::set_free_beyond(RESERVE + 64);
    assert_eq!(load(&image(8)), Err(ElfError::MemoryAllocationFailed));
    assert_eq!(phys::promised(), 0, "the four frames not taken are given back");
}

#[test]
fn frames_another_load_was_promised_are_not_promised_again() {
    phys::boot(16);
    phys::set_free_beyond(RESERVE);
    // The free count admits the image: 8 pages and the reserve fit in 4 112.
    let held = FramePromise::new(10, 0).expect("the other load");
    assert_eq!(load(&image(8)), Err(ElfError::MemoryAllocationFailed));
    assert_eq!(phys::in_use(), 0, "refused before any frame is taken");
    assert_eq!(phys::promised(), 10);
    drop(held);
    assert_eq!(load(&image(8)), Ok(()));
    assert_eq!(phys::promised(), 0);
}

#[test]
fn a_promise_never_takes_more_frames_than_it_holds() {
    phys::boot(16);
    let mut two = FramePromise::new(2, 0).expect("two frames");
    assert!(two.frame().is_some() && two.frame().is_some());
    assert!(two.frame().is_none(), "a third frame is no frame of this promise");
    drop(two);
    assert_eq!(phys::promised(), 0);
    assert_eq!(phys::in_use(), 2);
}

#[test]
fn the_loader_takes_its_page_frames_from_the_promise_alone() {
    let page = include_str!("../../../src/elf/loader/core/load_segment/populate_page.rs");
    assert!(page.contains("let frame = promise.frame().ok_or(ElfError::MemoryAllocationFailed)?;"));
    assert!(!page.contains("::allocate_frame"), "a page frame taken outside the promise");
}
