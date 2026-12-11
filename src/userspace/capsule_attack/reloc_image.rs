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

//! The image of the relocation attack of the loader (NKA-2026-020), built in
//! memory: a static image whose two-page writable segment is named by one
//! RELATIVE entry, read through a PT_DYNAMIC from a read-only segment of its
//! own, with an executable page for the entry address.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use crate::elf::loader::R_NATIVE_RELATIVE;
use crate::elf::types::elf_machine::EM_NATIVE;

/// The load base of the static image (elf/loader/core/loader/state.rs).
pub(super) const BASE: u64 = 0x40_0000;
/// The first page of the writable segment and its length, link-time addresses.
pub(super) const DATA: u64 = 0x1000;
const DATA_LEN: u64 = 0x2000;
const RELA_VA: u64 = 0x8000;
const TEXT_VA: u64 = 0xa000;

const PT_LOAD: u32 = 1;
const PT_DYNAMIC: u32 = 2;
const PF_X: u32 = 1;
const PF_W: u32 = 2;
const PF_R: u32 = 4;
const EHDR: usize = 64;
const PHDR: usize = 56;
const PHNUM: usize = 4;
const DYN_LEN: usize = 16 * 3;
const RELA_LEN: usize = 24;

fn put(out: &mut [u8], at: usize, bytes: &[u8]) {
    out[at..at + bytes.len()].copy_from_slice(bytes);
}

fn phdr(out: &mut [u8], index: usize, kind: u32, flags: u32, va: u64, off: usize, filesz: usize, memsz: u64) {
    let at = EHDR + index * PHDR;
    put(out, at, &kind.to_le_bytes());
    put(out, at + 4, &flags.to_le_bytes());
    put(out, at + 8, &(off as u64).to_le_bytes());
    put(out, at + 16, &va.to_le_bytes());
    put(out, at + 24, &va.to_le_bytes());
    put(out, at + 32, &(filesz as u64).to_le_bytes());
    put(out, at + 40, &memsz.to_le_bytes());
    put(out, at + 48, &1u64.to_le_bytes());
}

/// The image with one RELATIVE entry storing `BASE + addend` at `r_offset`.
pub(super) fn image(r_offset: u64, addend: u64) -> Vec<u8> {
    let dyn_off = EHDR + PHDR * PHNUM;
    let rela_off = dyn_off + DYN_LEN;
    let mut out = vec![0u8; rela_off + RELA_LEN];
    put(&mut out, 0, &[0x7f, b'E', b'L', b'F', 2, 1, 1, 0]);
    put(&mut out, 16, &2u16.to_le_bytes());
    put(&mut out, 18, &EM_NATIVE.to_le_bytes());
    put(&mut out, 20, &1u32.to_le_bytes());
    put(&mut out, 24, &TEXT_VA.to_le_bytes());
    put(&mut out, 32, &(EHDR as u64).to_le_bytes());
    put(&mut out, 52, &(EHDR as u16).to_le_bytes());
    put(&mut out, 54, &(PHDR as u16).to_le_bytes());
    put(&mut out, 56, &(PHNUM as u16).to_le_bytes());
    phdr(&mut out, 0, PT_LOAD, PF_R | PF_W, DATA, 0, 0, DATA_LEN);
    phdr(&mut out, 1, PT_DYNAMIC, PF_R, 0x9000, dyn_off, DYN_LEN, DYN_LEN as u64);
    phdr(&mut out, 2, PT_LOAD, PF_R, RELA_VA, rela_off, RELA_LEN, RELA_LEN as u64);
    phdr(&mut out, 3, PT_LOAD, PF_R | PF_X, TEXT_VA, 0, 0, 0x1000);
    put(&mut out, dyn_off, &7u64.to_le_bytes());
    put(&mut out, dyn_off + 8, &RELA_VA.to_le_bytes());
    put(&mut out, dyn_off + 16, &8u64.to_le_bytes());
    put(&mut out, dyn_off + 24, &(RELA_LEN as u64).to_le_bytes());
    put(&mut out, rela_off, &r_offset.to_le_bytes());
    put(&mut out, rela_off + 8, &R_NATIVE_RELATIVE.to_le_bytes());
    put(&mut out, rela_off + 16, &addend.to_le_bytes());
    out
}
