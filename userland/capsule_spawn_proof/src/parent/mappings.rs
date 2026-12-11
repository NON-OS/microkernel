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

//! Part of a mapping unmapped and mapped again, and the mmap flags at their edges.

use crate::raw;

/// What the C library does to make part of a PROT_NONE stretch writable
/// (thread stacks in musl; there is no MkMprotect): map sixteen pages, unmap
/// the middle eight, map those eight again at their own address, write them,
/// and unmap each piece.
pub(super) fn remap_part() -> Result<String, String> {
    const P: u64 = 4096;
    const READ_WRITE: u64 = 0x3;
    let base = raw::call4(raw::MMAP, 0, 16 * P, READ_WRITE, 0);
    if base <= 0 {
        return Err(format!("mmap of 16 pages: {base}"));
    }
    let base = base as u64;
    let mid = base + 4 * P;
    let rc = raw::call4(raw::MUMP, mid, 8 * P, 0, 0);
    if rc != 0 {
        return Err(format!("munmap of the middle: {rc}"));
    }
    let again = raw::call4(raw::MMAP, mid, 8 * P, READ_WRITE, 0);
    if again != mid as i64 {
        return Err(format!("mmap of the middle again at {mid:#x}: {again}"));
    }
    // SAFETY: the eight pages were just mapped read-write at `mid`.
    unsafe { core::ptr::write_volatile((mid + 7 * P) as *mut u64, 0x5a5a) };
    for (at, pages) in [(base, 4), (mid, 8), (base + 12 * P, 4)] {
        let rc = raw::call4(raw::MUMP, at, pages * P, 0, 0);
        if rc != 0 {
            return Err(format!("munmap of {pages} pages at {at:#x}: {rc}"));
        }
    }
    Ok("16 pages mapped, the middle 8 unmapped and mapped again in place, every piece unmapped"
        .into())
}

/// The flags of MMAP at their edges: a bit the kernel does not know is refused, not
/// ignored; MAP_GUARDED is refused with an address the caller names; a guarded
/// range maps and unmaps whole, and part of it is refused.
pub(super) fn mmap_flags() -> Result<String, String> {
    const P: u64 = 4096;
    const READ_WRITE: u64 = 0x3;
    const GUARDED: u64 = 0x100;
    for bit in [0x8u64, 0x80, 0x200, 1 << 31] {
        let rc = raw::call4(raw::MMAP, 0, P, READ_WRITE | bit, 0);
        if rc != raw::EINVAL {
            return Err(format!("unknown flag {bit:#x}: {rc}, not EINVAL"));
        }
    }
    let plain = raw::call4(raw::MMAP, 0, 4 * P, READ_WRITE, 0);
    if plain <= 0 {
        return Err(format!("plain mmap: {plain}"));
    }
    let plain = plain as u64;
    if raw::call4(raw::MUMP, plain, 4 * P, 0, 0) != 0 {
        return Err("munmap of the plain range".into());
    }
    let rc = raw::call4(raw::MMAP, plain, 4 * P, READ_WRITE | GUARDED, 0);
    if rc != raw::EINVAL {
        return Err(format!("guarded at a named address: {rc}, not EINVAL"));
    }
    let g = raw::call4(raw::MMAP, 0, 4 * P, READ_WRITE | GUARDED, 0);
    if g <= 0 {
        return Err(format!("guarded mmap: {g}"));
    }
    let g = g as u64;
    // SAFETY: the first and last pages of the four just mapped read-write.
    unsafe {
        core::ptr::write_volatile(g as *mut u64, 1);
        core::ptr::write_volatile((g + 3 * P) as *mut u64, 2);
    }
    let rc = raw::call4(raw::MUMP, g + P, P, 0, 0);
    if rc != raw::EINVAL {
        return Err(format!("munmap of part of a guarded range: {rc}, not EINVAL"));
    }
    let rc = raw::call4(raw::MUMP, g, 4 * P, 0, 0);
    if rc != 0 {
        return Err(format!("munmap of the guarded range: {rc}"));
    }
    Ok("unknown bits and a named address refused; a guarded range mapped, written, kept whole and unmapped".into())
}
