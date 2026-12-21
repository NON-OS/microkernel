// NONOS Operating System (AGPL-3.0-or-later)
//! The loader against the device windows of the broker (NKA-2026-041): a segment
//! with a page in either window is refused before any frame is taken, since
//! teardown leaves every page there to the broker by its address and would
//! never zero or free it. One just below a window still loads.

use super::load_segment::load_segment;
use crate::elf::errors::ElfError;
use crate::elf::types::ProgramHeader;
use crate::elf_image::{header, program, Ph, PF_R, PF_W, PT_LOAD};
use crate::memory::addr::VirtAddr;
use crate::phys;

const ASID: u32 = 5;
const WINDOWS: [(u64, u64); 2] = [
    (0x0000_0080_0000_0000, 0x0000_0090_0000_0000),
    (0x0000_00A0_0000_0000, 0x0000_00B0_0000_0000),
];

fn data(va: u64, memsz: u64) -> ProgramHeader {
    let bytes = program(0, &[], &[Ph { p_type: PT_LOAD, flags: PF_R | PF_W, va, memsz }]);
    let h = header(&bytes);
    crate::elf::loader::core::parse_header::parse_program_header_at(&bytes, &h, 3).unwrap()
}

fn load(va: u64, memsz: u64) -> Result<(), ElfError> {
    let bytes = program(0, &[], &[]);
    let mut promise = phys::FramePromise::new(16, 0).expect("frames");
    load_segment(&bytes, &data(va, memsz), VirtAddr::new(0), ASID, &mut promise)
}

#[test]
fn a_segment_with_a_page_in_either_window_is_refused_and_takes_nothing() {
    for &(lo, hi) in &WINDOWS {
        for (va, memsz) in
            [(lo, 0x1000), (lo - 0x1000, 0x1001), (hi - 0x1000, 0x1000), (lo + 0x5000, 0x10)]
        {
            phys::boot(8);
            assert_eq!(load(va, memsz), Err(ElfError::InvalidAddress), "{va:#x}+{memsz:#x}");
            assert_eq!(phys::in_use(), 0, "{va:#x}: a frame was taken");
        }
    }
}

#[test]
fn a_segment_just_outside_a_window_still_loads() {
    for &(lo, hi) in &WINDOWS {
        for va in [lo - 0x2000, hi] {
            phys::boot(8);
            assert_eq!(load(va, 0x2000), Ok(()), "{va:#x}");
            assert_eq!(phys::in_use(), 2);
        }
    }
}
