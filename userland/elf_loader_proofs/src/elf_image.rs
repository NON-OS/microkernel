// NONOS Operating System (AGPL-3.0-or-later)
//! A position-independent x86_64 ELF built in memory: a two-page writable
//! PT_LOAD at link address 0x1000, a PT_DYNAMIC naming a relocation table in
//! a read-only PT_LOAD of its own, and whatever further program headers and
//! entry address a test asks for. NKA-2026-020's reproduction uses the
//! writable segment and RELATIVE entries; NKA-2026-021's adds an executable
//! segment, an entry address and PT_GNU_RELRO.

use crate::elf::loader::core::relocate::R_NATIVE_RELATIVE;
use crate::elf::types::{elf_machine, ElfHeader};

/// The writable segment's first page, in link-time addresses.
pub const DATA: u64 = 0x1000;
/// The writable segment's length: two pages.
pub const DATA_LEN: u64 = 0x2000;
/// Where the relocation table is linked, in a read-only PT_LOAD of its own.
const RELA_VA: u64 = 0x8000;

pub const PT_LOAD: u32 = 1;
pub const PT_GNU_RELRO: u32 = 0x6474_e552;
pub const PF_X: u32 = 1;
pub const PF_W: u32 = 2;
pub const PF_R: u32 = 4;

const EHDR: usize = 64;
const PHDR: usize = 56;
const DYN_LEN: usize = 16 * 3;

/// A program header with no file bytes.
#[derive(Clone, Copy)]
pub struct Ph {
    pub p_type: u32,
    pub flags: u32,
    pub va: u64,
    pub memsz: u64,
}

fn put(out: &mut [u8], at: usize, bytes: &[u8]) {
    out[at..at + bytes.len()].copy_from_slice(bytes);
}

fn phdr(out: &mut [u8], index: usize, ph: Ph, off: u64, filesz: u64) {
    let at = EHDR + index * PHDR;
    put(out, at, &ph.p_type.to_le_bytes());
    put(out, at + 4, &ph.flags.to_le_bytes());
    put(out, at + 8, &off.to_le_bytes());
    put(out, at + 16, &ph.va.to_le_bytes());
    put(out, at + 24, &ph.va.to_le_bytes());
    put(out, at + 32, &filesz.to_le_bytes());
    put(out, at + 40, &ph.memsz.to_le_bytes());
    // No alignment, so a header's file offset need not match its address.
    put(out, at + 48, &1u64.to_le_bytes());
}

/// The image, carrying one RELATIVE entry per `(r_offset, r_addend)`.
pub fn image(relas: &[(u64, u64)]) -> Vec<u8> {
    program(0, relas, &[])
}

/// The image with entry address `entry`, the relocations `relas` and the
/// program headers `extra` after the three every image has.
pub fn program(entry: u64, relas: &[(u64, u64)], extra: &[Ph]) -> Vec<u8> {
    let phnum = 3 + extra.len();
    let dyn_off = EHDR + PHDR * phnum;
    let rela_off = dyn_off + DYN_LEN;
    let rela_len = 24 * relas.len();
    let mut out = vec![0u8; rela_off + rela_len];
    put(&mut out, 0, &[0x7f, b'E', b'L', b'F', 2, 1, 1, 0]);
    put(&mut out, 16, &3u16.to_le_bytes());
    // The machine and relocation the kernel takes on the host it is built
    // for: x86_64's on a PC, aarch64's on Apple silicon.
    put(&mut out, 18, &elf_machine::EM_NATIVE.to_le_bytes());
    put(&mut out, 20, &1u32.to_le_bytes());
    put(&mut out, 24, &entry.to_le_bytes());
    put(&mut out, 32, &(EHDR as u64).to_le_bytes());
    put(&mut out, 52, &(EHDR as u16).to_le_bytes());
    put(&mut out, 54, &(PHDR as u16).to_le_bytes());
    put(&mut out, 56, &(phnum as u16).to_le_bytes());
    let data = Ph { p_type: PT_LOAD, flags: PF_R | PF_W, va: DATA, memsz: DATA_LEN };
    phdr(&mut out, 0, data, 0, 0);
    let dynamic = Ph { p_type: 2, flags: PF_R, va: 0x9000, memsz: DYN_LEN as u64 };
    phdr(&mut out, 1, dynamic, dyn_off as u64, DYN_LEN as u64);
    let table = Ph { p_type: PT_LOAD, flags: PF_R, va: RELA_VA, memsz: rela_len as u64 };
    phdr(&mut out, 2, table, rela_off as u64, rela_len as u64);
    for (i, ph) in extra.iter().enumerate() {
        phdr(&mut out, 3 + i, *ph, 0, 0);
    }
    put(&mut out, dyn_off, &7u64.to_le_bytes());
    put(&mut out, dyn_off + 8, &RELA_VA.to_le_bytes());
    put(&mut out, dyn_off + 16, &8u64.to_le_bytes());
    put(&mut out, dyn_off + 24, &(rela_len as u64).to_le_bytes());
    for (i, (r_offset, r_addend)) in relas.iter().enumerate() {
        let at = rela_off + 24 * i;
        put(&mut out, at, &r_offset.to_le_bytes());
        put(&mut out, at + 8, &R_NATIVE_RELATIVE.to_le_bytes());
        put(&mut out, at + 16, &r_addend.to_le_bytes());
    }
    out
}

/// The header of `bytes`, read as the loader reads it.
pub fn header(bytes: &[u8]) -> ElfHeader {
    crate::elf::loader::core::parse_header::parse_elf_header(bytes).expect("header")
}

/// How many program headers `bytes` carries.
pub fn ph_count(bytes: &[u8]) -> usize {
    u16::from_le_bytes([bytes[56], bytes[57]]) as usize
}
