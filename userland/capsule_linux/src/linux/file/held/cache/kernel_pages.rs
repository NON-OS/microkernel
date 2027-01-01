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

//! `KernelPages`: the pages of a large held copy (room.rs), mapped by the kernel for this
//! process alone.

use nonos_libc::{mk_munmap, slice::service::mmap_fresh};

const PROT_READ_WRITE: u32 = 0x3;

pub struct KernelPages;

impl super::room::Source for KernelPages {
    fn fresh(span: usize) -> Option<*mut u8> {
        mmap_fresh(span, PROT_READ_WRITE).ok()
    }

    fn back(at: *mut u8, span: usize) {
        let _ = mk_munmap(at, span);
    }
}
