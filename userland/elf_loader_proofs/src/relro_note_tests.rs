// NONOS Operating System (AGPL-3.0-or-later)
//! The RELRO span the loader made read only is noted with the address
//! space, for MkMprotect to refuse write on (src/memory/paging/manager/
//! api/relro_in_asid.rs); a span it could not note fails the load.

use super::relro::enforce_relro;
use crate::elf::errors::ElfError;
use crate::elf_image::{header, ph_count, program, Ph, DATA, PF_R, PT_GNU_RELRO};
use crate::memory::addr::VirtAddr;
use crate::memory::paging::types::PagePermissions;
use crate::phys;

const ASID: u32 = 1;
const BASE: u64 = 0x40_0000;

fn relro(va: u64, memsz: u64) -> Result<(), ElfError> {
    let bytes = program(0, &[], &[Ph { p_type: PT_GNU_RELRO, flags: PF_R, va, memsz }]);
    let h = header(&bytes);
    enforce_relro(&bytes, &h, ph_count(&bytes), VirtAddr::new(BASE), ASID)
}

fn boot_data() {
    let rw = PagePermissions::READ | PagePermissions::WRITE | PagePermissions::USER;
    phys::boot(2);
    phys::map(ASID, BASE + DATA, 0, rw);
    phys::map(ASID, BASE + DATA + 0x1000, 1, rw);
}

#[test]
fn the_span_made_read_only_is_noted_from_its_first_page() {
    boot_data();
    assert_eq!(relro(DATA + 0x10, 0x800), Ok(()));
    assert_eq!(phys::relro_in_asid(ASID), Some((BASE + DATA, BASE + DATA + 0x810)));
}

#[test]
fn no_span_no_note() {
    boot_data();
    assert_eq!(phys::relro_in_asid(ASID), None);
}

#[test]
fn a_span_that_cannot_be_noted_fails_the_load() {
    boot_data();
    phys::refuse_relro();
    assert_eq!(relro(DATA, 0x800), Err(ElfError::RelocationFailed));
}
