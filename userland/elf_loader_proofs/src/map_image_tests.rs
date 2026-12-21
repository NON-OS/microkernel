// NONOS Operating System (AGPL-3.0-or-later)
//! PT_LOADs that share a page. The loader gives the pages of every segment fresh
//! frames, and the mapper replaces a present leaf without freeing its frame
//! (src/memory/paging/manager/mapping/install_in_asid.rs:51-53), so a second
//! segment on a page the first one mapped orphaned a frame that no table
//! reaches and no teardown frees. `map_image` refuses such an image before
//! it maps anything.

use super::load_segment::load_segment;
use super::map_image::map_image;
use crate::elf::errors::ElfError;
use crate::elf::types::ProgramHeader;
use crate::elf_image::{header, ph_count, program, Ph, PF_R, PF_W, PF_X, PT_LOAD};
use crate::memory::addr::VirtAddr;
use crate::phys;

const ASID: u32 = 4;
const BASE: u64 = 0x40_0000;

fn load(va: u64, memsz: u64, flags: u32) -> Ph {
    Ph { p_type: PT_LOAD, flags, va, memsz }
}

fn phdr(p: Ph) -> ProgramHeader {
    let bytes = program(0, &[], &[p]);
    let h = header(&bytes);
    crate::elf::loader::core::parse_header::parse_program_header_at(&bytes, &h, 3).unwrap()
}

#[test]
fn a_second_segment_over_a_mapped_page_is_refused_and_orphans_nothing() {
    // What load_entry_into did before map_image: each PT_LOAD mapped in
    // turn, the last page of the text and the first page one page of the data. The
    // mapper replaced the leaf of the text page and its frame was reachable from
    // nothing; a fresh install now refuses the page (NKA-2026-042), and the
    // frame taken for it goes back.
    phys::boot(8);
    let bytes = program(0, &[], &[]);
    let text = phdr(load(0x10_0000, 0x1800, PF_R | PF_X));
    let data = phdr(load(0x10_1800, 0x800, PF_R | PF_W));
    let mut promise = phys::FramePromise::new(8, 0).expect("frames");
    load_segment(&bytes, &text, VirtAddr::new(BASE), ASID, &mut promise).unwrap();
    assert_eq!(
        load_segment(&bytes, &data, VirtAddr::new(BASE), ASID, &mut promise),
        Err(ElfError::MemoryAllocationFailed)
    );
    assert_eq!(phys::in_use(), 2);
    assert_eq!(phys::orphans(), 0, "every frame taken is mapped or given back");
}

#[test]
fn an_image_whose_segments_share_a_page_is_refused_before_anything_is_mapped() {
    phys::boot(16);
    let shared = [load(0x10_0000, 0x1800, PF_R | PF_X), load(0x10_1800, 0x800, PF_R | PF_W)];
    let bytes = program(0, &[], &shared);
    let h = header(&bytes);
    assert_eq!(
        map_image(&bytes, &h, ph_count(&bytes), VirtAddr::new(BASE), ASID),
        Err(ElfError::InvalidAddress)
    );
    assert_eq!(phys::in_use(), 0);
}

#[test]
fn segments_on_pages_of_their_own_are_all_mapped() {
    // The layout lld gave the vfs capsule: R at 0, R E at 0x3e540, RW at
    // 0x57f40 through 0x59000, RW at 0x59878; no page holds two of them.
    phys::boot(160);
    let lld = [
        load(0x0, 0x3d534, PF_R),
        load(0x3e540, 0x189fa, PF_R | PF_X),
        load(0x57f40, 0x10c0, PF_R | PF_W),
        load(0x59878, 0x88, PF_R | PF_W),
    ];
    let bytes = program(0, &[], &lld);
    let h = header(&bytes);
    // The two PT_LOADs sit of the fixture at 0x1000 and 0x8000; move the
    // image so they do not meet the lld layout.
    let r = map_image(&bytes, &h, ph_count(&bytes), VirtAddr::new(BASE), ASID);
    assert_eq!(
        r,
        Err(ElfError::InvalidAddress),
        "the fixture's own data page overlaps 0x0-0x3e000"
    );
    let mut only = lld.to_vec();
    only.iter_mut().for_each(|p| p.va += 0x10_0000);
    let bytes = program(0, &[], &only);
    let h = header(&bytes);
    assert_eq!(map_image(&bytes, &h, ph_count(&bytes), VirtAddr::new(BASE), ASID), Ok(()));
    assert_eq!(phys::orphans(), 0);
}

#[test]
fn a_segment_ending_exactly_where_the_next_page_starts_does_not_overlap() {
    phys::boot(16);
    let touching = [load(0x10_0000, 0x1000, PF_R | PF_X), load(0x10_1000, 0x10, PF_R | PF_W)];
    let bytes = program(0, &[], &touching);
    let h = header(&bytes);
    assert_eq!(map_image(&bytes, &h, ph_count(&bytes), VirtAddr::new(BASE), ASID), Ok(()));
    assert_eq!(phys::orphans(), 0);
}
