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
//! machine has free. The largest class of abi/engine.toml [tiers_v1] the
//! free memory reaches sizes it to the class models, windows and caches.
//! With no class, a quarter of what is free, between 64 MiB and 4 GiB, and
//! models up to half the heap are held in memory; larger ones ride the
//! tide, which needs only a layer or two of the model at a time.

use crate::sizing::{heap_bytes, model_bytes};
use crate::stats::{note, say};
use core::mem::size_of;
use nonos_libc::procstat::PROC_STAT_VERSION;
use nonos_libc::{
    heap_init, heap_init_sized, mk_proc_stat, HeapError, ProcStatEntry, ProcStatHeader,
};
use tide_engine::tiers::{self, Class};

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

/// The heap made: the bytes of models it may hold, and the class it was
/// sized for, if any.
pub struct Sized {
    pub budget: usize,
    pub class: Option<&'static Class>,
}

/// Makes the heap, or None when there is no heap at all.
pub fn init() -> Option<Sized> {
    let free = free_bytes().unwrap_or_else(|| {
        crate::stats::note(b"[TIDE] memory: the kernel gave no free size; the heap starts small\n");
        0
    });
    // No line here may allocate: the heap does not exist until it is made.
    let free_mib = (free >> 20) as u64;
    let chosen = tiers::choose(free_mib);
    match chosen.and_then(|c| Ok((c, heap_bytes(c)?, model_bytes(c)?))) {
        Ok((class, heap, models)) => match usize::try_from(heap).map(heap_init_sized) {
            Ok(Ok(())) => {
                say(format_args!(
                    "[TIDE] tier {}: heap {} MiB of {free_mib} MiB free\n",
                    class.name,
                    heap >> 20
                ));
                return Some(Sized { budget: models as usize, class: Some(class) });
            }
            Ok(Err(e)) => {
                say(format_args!(
                    "[TIDE] tier {}: no heap of {} MiB of {free_mib} MiB free ({})\n",
                    class.name,
                    heap >> 20,
                    refused(e)
                ));
                if let Some(made) = largest(heap as usize) {
                    say(format_args!(
                        "[TIDE] tier {}: the largest heap made is {} MiB\n",
                        class.name,
                        made >> 20
                    ));
                    return Some(Sized { budget: made / 2, class: None });
                }
            }
            Err(_) => say(format_args!(
                "[TIDE] tier {}: a heap of {} MiB is past the address space\n",
                class.name,
                heap >> 20
            )),
        },
        Err(why) => say(format_args!(
            "[TIDE] tier: none of {free_mib} MiB free ({why:?}); no set is served\n"
        )),
    }
    for size in crate::text::heap_sizes(free) {
        if heap_init_sized(size).is_ok() {
            return Some(Sized { budget: size / 2, class: None });
        }
    }
    let fallback = heap_init().ok();
    if fallback.is_some() {
        note(b"[TIDE] memory: no sized heap; every model rides the tide\n");
    }
    fallback.map(|()| Sized { budget: 0, class: None })
}

/// Why the heap was not made, in words.
fn refused(e: HeapError) -> &'static str {
    match e {
        HeapError::AlreadyInitialized => "a heap was made already",
        HeapError::MmapFailed => "the kernel mapped no such region",
        HeapError::NotInitialized | HeapError::NotContiguous => "the region was not one run",
    }
}

/// The largest heap below `refused` bytes the kernel makes, stepping down by
/// 128 MiB: what the machine can give the engine when the heap of its class was
/// refused, said so the memory of the class can be checked against it.
fn largest(refused: usize) -> Option<usize> {
    const STEP: usize = 128 << 20;
    let mut size = refused.saturating_sub(STEP);
    while size >= crate::text::HEAP_MIN {
        if heap_init_sized(size).is_ok() {
            return Some(size);
        }
        size -= STEP;
    }
    None
}
