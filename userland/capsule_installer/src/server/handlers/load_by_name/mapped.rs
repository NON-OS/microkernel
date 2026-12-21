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
//! The image of a launcher load in a mapping of its own (ADR 0004, cost page,
//! the installer): read a chunk at a time into fresh pages and unmapped once
//! the load returns, so an image up to the broker bound never stays in a heap
//! that does not shrink.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs::{lookup, VfsStream};
use nonos_libc::mk_munmap;
use nonos_libc::slice::service::mmap_fresh;

const PAGE: usize = 4096;
/// The bytes of one vfs read.
const CHUNK: usize = 64 * 1024;
/// Read and write.
const PROT_RW: u32 = 0x1 | 0x2;

/// A file read whole into fresh pages, unmapped when dropped.
pub(super) struct Mapped {
    base: *mut u8,
    /// Bytes of the file, all written.
    len: usize,
    /// Bytes mapped: `len` rounded up to a page, at least one page.
    span: usize,
}

impl Mapped {
    /// The file at `path`, at most `most` bytes, read whole: refused when it
    /// is missing or a directory, past `most`, or not the length vfs gave.
    pub(super) fn read(pid: u32, path: &[u8], most: u32) -> Result<Self, &'static str> {
        let Ok(Some((size, false))) = lookup(pid, path) else { return Err("artifact missing") };
        let len = u32::try_from(size).ok().filter(|&l| l <= most).ok_or("artifact past its cap")?;
        let len = usize::try_from(len).map_err(|_| "artifact past its cap")?;
        let span = len.max(1).checked_next_multiple_of(PAGE).ok_or("artifact past its cap")?;
        let base = mmap_fresh(span, PROT_RW).map_err(|_| "no mapping for the image")?;
        let mut image = Mapped { base, len: 0, span };
        let mut stream = VfsStream::open(pid, path)?;
        let mut chunk = Vec::new();
        chunk.try_reserve(CHUNK).map_err(|_| "no room for a chunk")?;
        while image.len < len {
            chunk.clear();
            let want = (len - image.len).min(CHUNK);
            let n = stream.read_into(u32::try_from(want).unwrap_or(0), &mut chunk)?;
            let got = chunk.get(..n).filter(|_| n != 0 && n <= want).ok_or("artifact cut")?;
            let (at, end) = (image.len, image.len.checked_add(n).ok_or("artifact cut")?);
            image.pages().get_mut(at..end).ok_or("artifact cut")?.copy_from_slice(got);
            image.len = end;
        }
        chunk.clear();
        if stream.read_into(1, &mut chunk)? != 0 {
            return Err("artifact past the length vfs gave");
        }
        Ok(image)
    }

    /// The bytes of the file.
    pub(super) fn bytes(&self) -> &[u8] {
        // SAFETY: `base` is the start of a mapping of `span` bytes this value
        // alone holds, readable and writable, from `mmap_fresh`, unmapped only
        // in `drop`; `len <= span` and the first `len` bytes are written.
        unsafe { core::slice::from_raw_parts(self.base, self.len) }
    }

    fn pages(&mut self) -> &mut [u8] {
        // SAFETY: as `bytes`, over all `span` bytes, which `mmap_fresh` gave
        // zeroed; `&mut self` keeps every other view of them out meanwhile.
        unsafe { core::slice::from_raw_parts_mut(self.base, self.span) }
    }
}

impl Drop for Mapped {
    fn drop(&mut self) {
        let _ = mk_munmap(self.base, self.span);
    }
}
