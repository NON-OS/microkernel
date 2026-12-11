// NONOS Operating System (AGPL-3.0-or-later)
//! Where the relocation pass finds its table (src/elf/loader/core/
//! rela_table.rs): a table whose PT_LOAD puts it near 2^64, past the file
//! end, or across it refuses the image, rather than overflowing the pass
//! sums (an abort in the kernel) or skipping the table (an unrelocated run).

use super::relocate::apply_relative_relocations;
use crate::elf::errors::ElfError;
use crate::elf_image::{header, image, DATA};
use crate::memory::addr::VirtAddr;
use crate::memory::paging::types::PagePermissions;
use crate::phys;

const ASID: u32 = 7;
const BASE: u64 = 0x40_0000;
/// The p_offset of Header 2: past the ELF header, two program headers and two
/// words into the third.
const TABLE_P_OFFSET: usize = 64 + 2 * 56 + 8;

/// Relocate the image the PT_LOAD of whose relocation table (header 2) says its
/// bytes start at `p_offset` in the file.
fn table_at(p_offset: u64) -> Result<(), ElfError> {
    phys::boot(4);
    let rw = PagePermissions::READ | PagePermissions::WRITE | PagePermissions::USER;
    phys::map(ASID, BASE + DATA, 0, rw);
    let mut bytes = image(&[(DATA, 1)]);
    bytes[TABLE_P_OFFSET..TABLE_P_OFFSET + 8].copy_from_slice(&p_offset.to_le_bytes());
    let h = header(&bytes);
    apply_relative_relocations(&bytes, &h, 3, VirtAddr::new(BASE), ASID)
}

fn refused_and_untouched(p_offset: u64) {
    assert_eq!(table_at(p_offset), Err(ElfError::DynamicSectionError), "{p_offset:#x}");
    assert!(phys::frame(0).iter().all(|b| *b == 0), "{p_offset:#x} wrote");
}

#[test]
fn a_relocation_table_offset_near_2_64_is_refused_not_overflowed() {
    for p_offset in [u64::MAX, u64::MAX - 8, u64::MAX - 23, 0xffff_ffff_ffff_ff00] {
        refused_and_untouched(p_offset);
    }
}

#[test]
fn a_relocation_table_past_or_across_the_file_end_is_refused_not_skipped() {
    let len = image(&[(DATA, 1)]).len() as u64;
    for p_offset in [len, len - 23, len - 1, len + 4096] {
        refused_and_untouched(p_offset);
    }
}

#[test]
fn the_table_where_the_image_puts_it_is_applied() {
    let len = image(&[(DATA, 1)]).len() as u64;
    assert_eq!(table_at(len - 24), Ok(()));
    let word = u64::from_le_bytes(phys::frame(0)[..8].try_into().unwrap_or([0; 8]));
    assert_eq!(word, BASE + 1);
}
