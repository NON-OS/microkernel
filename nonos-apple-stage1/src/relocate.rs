// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Applying the stage's own relocations, so it runs wherever iBoot put it.
//!
//! The stage is linked at 0 as a static position-independent executable,
//! as m1n1 is, and loaded raw at an address iBoot picks. Code reaches
//! everything PC-relative; a pointer stored in data is left by the linker
//! as an R_AARCH64_RELATIVE entry, to be written as the load address plus
//! its addend (AArch64 ELF ABI, IHI 0056, 5.7.10). This runs before any
//! other Rust, from the entry code, so it touches no static and cannot
//! panic; every entry is checked before the first is written, so a refused
//! image is left exactly as it was loaded.

/// One `Elf64_Rela`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rela {
    pub offset: u64,
    pub info: u64,
    pub addend: u64,
}

pub const R_AARCH64_RELATIVE: u64 = 1027;
/// iBoot places boot objects on page boundaries; Apple's pages are 16 KiB.
pub const LOAD_ALIGN: u64 = 0x4000;

/// Why the image was not relocated: the value the entry code stops on.
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    LoadMisaligned = 1,
    NotRelative = 2,
    OutsideImage = 3,
    MisalignedPlace = 4,
}

/// Every entry checked against an image of `len` bytes linked at 0, and
/// the load address's alignment, before anything is written.
pub fn check(relas: &[Rela], load_base: u64, len: u64) -> Result<(), Refused> {
    if !load_base.is_multiple_of(LOAD_ALIGN) {
        return Err(Refused::LoadMisaligned);
    }
    for r in relas {
        if r.info & 0xffff_ffff != R_AARCH64_RELATIVE {
            return Err(Refused::NotRelative);
        }
        if len < 8 || r.offset > len - 8 {
            return Err(Refused::OutsideImage);
        }
        if !r.offset.is_multiple_of(8) {
            return Err(Refused::MisalignedPlace);
        }
    }
    Ok(())
}

/// The value written at each entry's place: the load address plus its
/// addend. Wrapping, to keep panic paths out of code that runs first.
pub fn value(r: &Rela, load_base: u64) -> u64 {
    r.addend.wrapping_add(load_base)
}
