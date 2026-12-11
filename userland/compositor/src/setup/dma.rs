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
//! Whether this boot runs with device DMA unconfined: the no-IOMMU posture,
//! which the kernel marks in the header of MkProcStat (`BOOT_DMA_UNCONFINED`).
//! It is read once, when a context is built; the posture of a boot never
//! changes. A kernel that will not answer is taken as confined, as an
//! the zero reads of older kernel.

use core::mem::size_of;

use nonos_libc::procstat_header::BOOT_DMA_UNCONFINED;
use nonos_libc::{slice::bytes::proc_stat_into, ProcStatEntry, ProcStatHeader};

const LEN: usize = size_of::<ProcStatHeader>() + size_of::<ProcStatEntry>();

pub fn unconfined() -> bool {
    let mut buf = [0u8; LEN];
    if proc_stat_into(&mut buf[..]) < 0 {
        return false;
    }
    // SAFETY: `buf` is at least a header long and the kernel wrote one at
    // its start; read unaligned, and every field is an integer.
    let h = unsafe { core::ptr::read_unaligned(buf.as_ptr() as *const ProcStatHeader) };
    h.boot_flags & BOOT_DMA_UNCONFINED != 0
}
