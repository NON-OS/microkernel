// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The loaded kernel against the file that was checked (recheck.rs).

use super::kernel::KernelImage;
use super::recheck::{is_what_was_checked, Part};
use super::segment_layout::MAX_KERNEL_SEGMENTS;

/// The kernel file as the verifier read it, and the hash its signature covers.
#[derive(Debug, Clone, Copy, Default)]
pub struct CheckedFile {
    pub base: u64,
    pub len: usize,
    pub hash: [u8; 32],
}

impl KernelImage {
    /// Record what later checks hold this image to. An image whose addresses
    /// the loader rewrote as it placed it (ET_DYN, no segment table) is no
    /// longer the bytes of its file, so that one is held to itself as placed.
    ///
    /// # Safety
    /// As for `is_what_was_checked`, and `elf` lives as long as the image.
    pub unsafe fn hold_to(&mut self, elf: &[u8], hash: [u8; 32]) {
        self.file = CheckedFile { base: elf.as_ptr() as u64, len: elf.len(), hash };
        if self.segment_count == 0 {
            // SAFETY: the image allocation, which the loader filled.
            let placed = unsafe { self.placed() };
            let hash = *blake3::hash(placed).as_bytes();
            self.file = CheckedFile { base: self.address as u64, len: self.size, hash };
        }
    }

    unsafe fn placed(&self) -> &[u8] {
        // SAFETY: the contract of the callers: `size` bytes are mapped there.
        unsafe { core::slice::from_raw_parts(self.address as *const u8, self.size) }
    }

    /// Whether what lies loaded is still the file that was checked.
    ///
    /// # Safety
    /// The file and the loaded segments are mapped where they were when this
    /// image was made: until the CR3 write, or to the jump on aarch64.
    pub unsafe fn is_what_was_checked(&self) -> bool {
        if self.file.base == 0 {
            return false;
        }
        if self.segment_count == 0 {
            // SAFETY: the contract of this fn.
            return blake3::hash(unsafe { self.placed() }).as_bytes() == &self.file.hash;
        }
        // SAFETY: `file` is the slice run_elf_parse recorded, which the boot
        // path keeps for the kernel and never frees.
        let file =
            unsafe { core::slice::from_raw_parts(self.file.base as *const u8, self.file.len) };
        let mut parts = [Part { offset: 0, loaded: &[], rest: &[] }; MAX_KERNEL_SEGMENTS];
        for (part, seg) in parts.iter_mut().zip(self.segments()) {
            // SAFETY: load_segments wrote `size` bytes at `phys`, the first
            // `file_size` of them from the file, inside the image allocation.
            let all =
                unsafe { core::slice::from_raw_parts(seg.phys as *const u8, seg.size as usize) };
            let (loaded, rest) = all.split_at(seg.file_size);
            *part = Part { offset: seg.file_offset, loaded, rest };
        }
        is_what_was_checked(file, &parts[..self.segment_count], &self.file.hash)
    }
}
