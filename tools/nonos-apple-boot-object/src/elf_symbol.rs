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

//! The value of one symbol from the ELF of the stage: `__image_end`, where the raw
//! image ends in memory and the header of the carried kernel begins. Only a
//! little-endian ELF64 for aarch64 is read, and every offset is bounded.

const SHT_SYMTAB: u32 = 2;
const EM_AARCH64: u16 = 183;
const SHDR_LEN: usize = 64;
const SYM_LEN: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElfError {
    /// Not a little-endian ELF64 for aarch64.
    NotStageElf,
    /// A header, table or name runs past the file.
    Truncated,
    /// No symbol table, or none of that name.
    NoSymbol,
}

fn bytes<const N: usize>(data: &[u8], at: usize) -> Result<[u8; N], ElfError> {
    let end = at.checked_add(N).ok_or(ElfError::Truncated)?;
    data.get(at..end).and_then(|s| s.try_into().ok()).ok_or(ElfError::Truncated)
}

fn u16_at(data: &[u8], at: usize) -> Result<u16, ElfError> {
    bytes(data, at).map(u16::from_le_bytes)
}

fn u32_at(data: &[u8], at: usize) -> Result<u32, ElfError> {
    bytes(data, at).map(u32::from_le_bytes)
}

fn u64_at(data: &[u8], at: usize) -> Result<usize, ElfError> {
    let v = bytes(data, at).map(u64::from_le_bytes)?;
    usize::try_from(v).map_err(|_| ElfError::Truncated)
}

/// The region a section header at `at` names: (offset, size).
fn region(elf: &[u8], at: usize) -> Result<(usize, usize), ElfError> {
    let (off, size) = (u64_at(elf, at + 0x18)?, u64_at(elf, at + 0x20)?);
    match off.checked_add(size) {
        Some(end) if end <= elf.len() => Ok((off, size)),
        _ => Err(ElfError::Truncated),
    }
}

/// The value of the symbol called `name`.
pub fn symbol(elf: &[u8], name: &str) -> Result<u64, ElfError> {
    let ident = elf.get(..6).ok_or(ElfError::NotStageElf)?;
    if ident[..4] != *b"\x7fELF" || ident[4] != 2 || ident[5] != 1 {
        return Err(ElfError::NotStageElf);
    }
    if u16_at(elf, 0x12)? != EM_AARCH64 {
        return Err(ElfError::NotStageElf);
    }
    let shoff = u64_at(elf, 0x28)?;
    let shnum = usize::from(u16_at(elf, 0x3C)?);
    if usize::from(u16_at(elf, 0x3A)?) != SHDR_LEN {
        return Err(ElfError::NotStageElf);
    }
    let header = |i: usize| -> Result<usize, ElfError> {
        let at = i.checked_mul(SHDR_LEN).and_then(|o| o.checked_add(shoff));
        let at = at.ok_or(ElfError::Truncated)?;
        bytes::<SHDR_LEN>(elf, at).map(|_| at)
    };
    for i in 0..shnum {
        let at = header(i)?;
        if u32_at(elf, at + 4)? != SHT_SYMTAB {
            continue;
        }
        let (syms, size) = region(elf, at)?;
        let link = usize::try_from(u32_at(elf, at + 0x28)?).map_err(|_| ElfError::Truncated)?;
        if link >= shnum {
            return Err(ElfError::Truncated);
        }
        let (strs, strs_len) = region(elf, header(link)?)?;
        let names = &elf[strs..strs + strs_len];
        for s in (syms..syms + size / SYM_LEN * SYM_LEN).step_by(SYM_LEN) {
            let at = usize::try_from(u32_at(elf, s)?).map_err(|_| ElfError::Truncated)?;
            let rest = names.get(at..).ok_or(ElfError::Truncated)?;
            let end = rest.iter().position(|&b| b == 0).ok_or(ElfError::Truncated)?;
            if &rest[..end] == name.as_bytes() {
                return bytes(elf, s + 8).map(u64::from_le_bytes);
            }
        }
    }
    Err(ElfError::NoSymbol)
}
