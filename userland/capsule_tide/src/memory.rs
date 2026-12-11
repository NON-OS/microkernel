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
//! The heap is backed when it is made, so it is sized once, from what the
//! machine has free: a quarter of it, between 64 MiB and 4 GiB. Models up to
//! half the heap are held in memory; larger ones ride the tide, which needs
//! only a layer or two of the model at a time.

use core::mem::size_of;
use nonos_libc::procstat::PROC_STAT_VERSION;
use nonos_libc::{heap_init, heap_init_sized, mk_proc_stat, ProcStatEntry, ProcStatHeader};

/// The kernel process-stat header: memory and processors.
pub fn stat() -> Option<ProcStatHeader> {
    let mut buf = [0u8; size_of::<ProcStatHeader>() + size_of::<ProcStatEntry>()];
    if mk_proc_stat(buf.as_mut_ptr(), 1) < 0 {
        return None;
    }
    // SAFETY: `buf` holds a whole header, and every bit pattern is a valid
    // ProcStatHeader, which is plain integers.
    let h: ProcStatHeader = unsafe { core::ptr::read_unaligned(buf.as_ptr().cast()) };
    (h.version >= PROC_STAT_VERSION && h.mem_total_kb > 0).then_some(h)
}

fn free_bytes() -> Option<usize> {
    stat().map(|h| h.mem_free_kb as usize * 1024)
}

/// Makes the heap; the bytes of models it may hold in memory, or None
/// when there is no heap at all.
pub fn init() -> Option<usize> {
    let free = free_bytes().unwrap_or_else(|| {
        crate::stats::note(b"[TIDE] memory: the kernel gave no free size; the heap starts small\n");
        0
    });
    for size in crate::text::heap_sizes(free) {
        if heap_init_sized(size).is_ok() {
            return Some(size / 2);
        }
    }
    let fallback = heap_init().ok();
    if fallback.is_some() {
        crate::stats::note(b"[TIDE] memory: no sized heap; every model rides the tide\n");
    }
    fallback.map(|()| 0)
}
