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

//! Where a relocation may read and write: inside the kernel image the
//! loader placed, `[base, base + len)`. The image was verified before it is
//! relocated, so an entry outside it is a malformed image, refused rather
//! than followed into the memory of the loader. Pure: boot_proofs.

/// Whether `[addr, addr + width)` lies inside `[base, base + len)`.
pub const fn within(base: u64, len: u64, addr: u64, width: u64) -> bool {
    let (Some(top), Some(end)) = (base.checked_add(len), addr.checked_add(width)) else {
        return false;
    };
    addr >= base && end <= top
}

/// The bytes a relocation of `r_type` writes at its target: 8, 4, or 0 for
/// one that writes nothing; None for a type the loader does not apply.
pub const fn width(r_type: u32) -> Option<u64> {
    use super::types::reloc_type::*;
    match r_type {
        R_X86_64_NONE | R_X86_64_PC32 | R_X86_64_PLT32 => Some(0),
        R_X86_64_RELATIVE | R_X86_64_64 | R_X86_64_GLOB_DAT | R_X86_64_JUMP_SLOT
        | R_X86_64_IRELATIVE => Some(8),
        R_X86_64_32 | R_X86_64_32S => Some(4),
        _ => None,
    }
}
