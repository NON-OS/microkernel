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

//! The bytes of a file a guest maps executable, held for the one mapping.
//! A library of a toolchain is larger than the heap of a run: the shared
//! library of rustc is 154 MB beside a heap of 64 MiB, or 288 MiB with
//! memory to spare (heap.rs), where one allocation of that size rarely
//! finds room. So a file read from a descriptor goes to fresh pages of this
//! process, a window at a time, and none of it stays in the heap. The
//! pages are this process's alone and written only here, before the proof:
//! what is proved is what is mapped, as with a buffer of the heap.

use alloc::vec::Vec;
use core::ops::Deref;

use nonos_libc::{mk_munmap, slice::service::mmap_fresh};

use super::map_exec_windows::fill_windows;

const PAGE: usize = 4096;
const PROT_READ_WRITE: u32 = 0x3;
/// The most a read asks for: only this passes through the heap at once.
const WINDOW: u32 = 1 << 20;

pub enum Held {
    Pages { at: *mut u8, len: usize },
    Heap(Vec<u8>),
}

/// `size` bytes from `read(offset, len)`, in pages of their own.
pub fn read_held(
    size: u64,
    read: impl FnMut(u64, u32) -> Result<Vec<u8>, &'static str>,
) -> Result<Held, &'static str> {
    let len = usize::try_from(size).map_err(|_| "larger than this process can hold")?;
    let span =
        len.max(1).checked_next_multiple_of(PAGE).ok_or("larger than this process can hold")?;
    let at = mmap_fresh(span, PROT_READ_WRITE)
        .map_err(|_| "no memory to hold the file whole to prove it")?;
    let held = Held::Pages { at, len };
    // SAFETY: `at` is a fresh mapping of `span >= len` bytes the kernel just
    // made for this process; nothing else points into it, and `held` unmaps
    // it only when dropped, after this borrow ends.
    let into = unsafe { core::slice::from_raw_parts_mut(at, len) };
    fill_windows(into, WINDOW, read)?;
    Ok(held)
}

impl Deref for Held {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            // SAFETY: the mapping of `len` bytes lives as long as `self`.
            Held::Pages { at, len } => unsafe { core::slice::from_raw_parts(*at, *len) },
            Held::Heap(bytes) => bytes,
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Held::Pages { at, len } = *self {
            let _ = mk_munmap(at, len.max(1).next_multiple_of(PAGE));
        }
    }
}
