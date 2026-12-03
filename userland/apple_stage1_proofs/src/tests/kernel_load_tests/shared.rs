// NONOS Operating System (AGPL-3.0-or-later)
//! Fixtures the kernel_load_tests parts share.

use super::*;

pub(super) const PT_LOAD: u32 = 1;
pub(super) const R: u32 = 4;
pub(super) const W: u32 = 2;
pub(super) const X: u32 = 1;

/// One program header: (type, flags, offset, vaddr, paddr, filesz, memsz).
pub(super) type Ph = (u32, u32, u64, u64, u64, u64, u64);

/// An ELF of `phs` with entry `entry`, type `e_type`, machine `machine`,
/// and an arm64 Image header claiming `image_size` at file offset `head_at`
/// (none when `image_size` is None). `len` bytes long.
pub(super) fn elf(
    e_type: u16,
    machine: u16,
    entry: u64,
    phs: &[Ph],
    head_at: usize,
    image_size: Option<u64>,
    len: usize,
) -> Vec<u8> {
    let mut b = vec![0u8; len];
    b[..4].copy_from_slice(b"\x7fELF");
    b[4] = 2;
    b[5] = 1;
    b[6] = 1;
    b[16..18].copy_from_slice(&e_type.to_le_bytes());
    b[18..20].copy_from_slice(&machine.to_le_bytes());
    b[24..32].copy_from_slice(&entry.to_le_bytes());
    b[32..40].copy_from_slice(&64u64.to_le_bytes());
    b[54..56].copy_from_slice(&56u16.to_le_bytes());
    b[56..58].copy_from_slice(&(phs.len() as u16).to_le_bytes());
    for (i, &(t, f, off, va, pa, fs, ms)) in phs.iter().enumerate() {
        let at = 64 + 56 * i;
        b[at..at + 4].copy_from_slice(&t.to_le_bytes());
        b[at + 4..at + 8].copy_from_slice(&f.to_le_bytes());
        for (k, v) in [off, va, pa, fs, ms].into_iter().enumerate() {
            b[at + 8 + 8 * k..at + 16 + 8 * k].copy_from_slice(&v.to_le_bytes());
        }
    }
    if let Some(size) = image_size {
        b[head_at + 16..head_at + 24].copy_from_slice(&size.to_le_bytes());
        b[head_at + 56..head_at + 60].copy_from_slice(b"ARM\x64");
    }
    b
}

pub(super) const TEXT: u64 = 0x8_0000;
pub(super) const DATA: u64 = 0x8_1000;

/// The shape of the QEMU check's entered kernel: text at 0x80000 holding
/// the entry and header, data with a BSS at 0x81000, a header claiming
/// room past the BSS.
pub(super) fn good() -> Vec<u8> {
    elf(
        3,
        183,
        TEXT,
        &[
            (PT_LOAD, R | X, 0x1000, TEXT, 0, 0x100, 0x100),
            (PT_LOAD, R | W, 0x2000, DATA, 0, 0x100, 0x1100),
        ],
        0x1000,
        Some(0x6100),
        0x2100,
    )
}

pub(super) fn layout() -> Layout {
    read(&good()).expect("the good kernel reads")
}
