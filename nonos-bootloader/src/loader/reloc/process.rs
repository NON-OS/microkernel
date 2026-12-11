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

use crate::loader::errors::LoaderError;
use crate::log::logger::{log_debug, log_error, log_info};

use super::bounds::{width, within};
use super::types::{reloc_type, Rela64, RelocationContext};

const OUTSIDE: LoaderError = LoaderError::MalformedElf("relocation outside the image");

pub fn process_relocations(ctx: &RelocationContext) -> Result<usize, LoaderError> {
    let mut count = 0;
    if let Some(at) = ctx.rela_addr {
        log_debug("reloc", "Processing RELA relocations");
        count += table(ctx, at, ctx.rela_size)?;
    }
    if let Some(at) = ctx.jmprel_addr {
        log_debug("reloc", "Processing PLT relocations");
        count += table(ctx, at, ctx.jmprel_size)?;
    }
    if count > 0 {
        log_info("reloc", "Relocations processed successfully");
    }
    Ok(count)
}

/// Every entry of the table of `size` bytes at `at`, which lies inside the
/// image, at the stride DT_RELAENT gives, no shorter than an entry.
fn table(ctx: &RelocationContext, at: u64, size: usize) -> Result<usize, LoaderError> {
    let entry = core::mem::size_of::<Rela64>();
    if size == 0 {
        return Ok(0);
    }
    if ctx.rela_ent < entry {
        return Err(LoaderError::MalformedElf("relocation entries shorter than Rela64"));
    }
    if !within(ctx.base_addr, ctx.image_len, at, size as u64) {
        return Err(OUTSIDE);
    }
    let n = size / ctx.rela_ent;
    for i in 0..n {
        // SAFETY: entry `i` starts at `at + i * rela_ent` and ends within
        // the table, which lies inside the placed image (checked above),
        // memory the loader allocated and filled; read unaligned, as the
        // image chose the address.
        let rela = unsafe {
            core::ptr::read_unaligned((at as *const u8).add(i * ctx.rela_ent) as *const Rela64)
        };
        apply_relocation(&rela, ctx)?;
    }
    Ok(n)
}

fn apply_relocation(rela: &Rela64, ctx: &RelocationContext) -> Result<(), LoaderError> {
    let r_type = rela.reloc_type();
    let Some(w) = width(r_type) else {
        log_error("reloc", "Unsupported relocation type");
        return Err(LoaderError::MalformedElf("unsupported relocation type"));
    };
    if w == 0 {
        return Ok(());
    }
    let target = ctx.base_addr.wrapping_add(rela.r_offset);
    if !within(ctx.base_addr, ctx.image_len, target, w) {
        return Err(OUTSIDE);
    }
    let (base, bias, addend) = (ctx.base_addr as i64, ctx.load_bias, rela.r_addend);
    let p64 = target as *mut u64;
    let p32 = target as *mut u32;
    // SAFETY: `[target, target + w)` lies inside the placed image (checked
    // just above), memory the loader allocated and owns while it relocates;
    // each slot is read and written unaligned, at the width its type names.
    unsafe {
        match r_type {
            reloc_type::R_X86_64_RELATIVE | reloc_type::R_X86_64_IRELATIVE => {
                p64.write_unaligned(base.wrapping_add(addend) as u64);
            }
            reloc_type::R_X86_64_64
            | reloc_type::R_X86_64_GLOB_DAT
            | reloc_type::R_X86_64_JUMP_SLOT => {
                p64.write_unaligned(p64.read_unaligned().wrapping_add(bias as u64));
            }
            reloc_type::R_X86_64_32 => {
                p32.write_unaligned((p32.read_unaligned() as i64).wrapping_add(bias) as u32);
            }
            _ => {
                let v = (p32.read_unaligned() as i32 as i64).wrapping_add(bias) as i32;
                p32.write_unaligned(v as u32);
            }
        }
    }
    Ok(())
}

pub fn process_elf_relocations(
    elf: &goblin::elf::Elf,
    base_addr: u64,
    load_bias: i64,
    image_len: u64,
    payload: &[u8],
) -> Result<usize, LoaderError> {
    use goblin::elf::program_header::PT_DYNAMIC;
    let Some(ph) = elf.program_headers.iter().find(|ph| ph.p_type == PT_DYNAMIC) else {
        log_debug("reloc", "No PT_DYNAMIC segment, skipping relocations");
        return Ok(0);
    };
    let (off, size) = (ph.p_offset as usize, ph.p_filesz as usize);
    let dynamic = off
        .checked_add(size)
        .and_then(|end| payload.get(off..end))
        .ok_or(LoaderError::SegmentOutOfBounds)?;
    let mut ctx = RelocationContext::new(base_addr, load_bias, image_len);
    ctx.parse_dynamic(dynamic);
    process_relocations(&ctx)
}
