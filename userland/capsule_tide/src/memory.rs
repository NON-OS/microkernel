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
//! The heap is sized once, from what the machine has free, and a class
//! heap is backed once the disk is read (`back`, `heap_back`). The largest
//! class of abi/engine.toml [tiers_v1] the free memory reaches sizes it to the
//! class models, windows and caches.
//! With no class, a quarter of what is free, between 64 MiB and 4 GiB, and
//! models up to half the heap are held in memory; larger ones ride the
//! tide, which needs only a layer or two of the model at a time.

use crate::sizing::{heap_bytes, held_bytes, model_bytes};
use crate::stats::{note, say};
use core::mem::size_of;
use nonos_libc::procstat::PROC_STAT_VERSION;
use nonos_libc::{
    heap_init, heap_init_sized, slice::bytes::proc_stat_into, ProcStatEntry, ProcStatHeader,
};
use tide_engine::tiers::{self, Class};

/// The kernel process-stat header: memory and processors.
pub fn stat() -> Option<ProcStatHeader> {
    let mut buf = [0u8; size_of::<ProcStatHeader>() + size_of::<ProcStatEntry>()];
    if proc_stat_into(&mut buf[..]) < 0 {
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
    /// The class the heap was reserved for, its bytes and the free MiB then,
    /// until the disk is read and the heap is backed (`back`).
    pub reserved: Option<(&'static Class, u64, u64)>,
}

/// Backs the heap of the class the disk carries (on_disk.rs), now that it
/// is read: none at all when it carries no class, so a machine without the
/// models holds no memory for them and maps none at its start.
pub fn back(sized: Sized) -> Sized {
    let Some((first, heap, free_mib)) = sized.reserved else { return sized };
    let want = crate::sizing::to_back(sized.class.and_then(|c| heap_bytes(c).ok()), heap);
    let weights = sized.class.and_then(|c| held_bytes(c).ok()).unwrap_or(0);
    let backed = want.is_some_and(|w| crate::heap_back::back(w, weights));
    if want.is_some() && !backed {
        crate::heap_steps::say_where();
    }
    let held = if backed { "backed" } else { "not backed" };
    say(format_args!(
        "[TIDE] tier {}: heap {} MiB of {free_mib} MiB free, {held}\n",
        first.name,
        heap >> 20
    ));
    if weights > 0 {
        say(format_args!(
            "[TIDE] weights: {} MiB of the heap kept for the held models, {} MiB asked\n",
            crate::host::ROOM.bytes() >> 20,
            weights >> 20
        ));
    }
    sized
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
                return Some(Sized {
                    budget: models as usize,
                    class: Some(class),
                    reserved: Some((class, heap, free_mib)),
                });
            }
            Ok(Err(e)) => {
                say(format_args!(
                    "[TIDE] tier {}: no heap of {} MiB of {free_mib} MiB free ({})\n",
                    class.name,
                    heap >> 20,
                    crate::heap_steps::refused(e)
                ));
                crate::heap_steps::say_where();
                if let Some(got) = crate::heap_steps::smaller(heap, models) {
                    say(format_args!(
                        "[TIDE] tier {}: heap {} MiB of the class's {} MiB, its models' {} MiB held\n",
                        class.name,
                        got >> 20,
                        heap >> 20,
                        models >> 20
                    ));
                    return Some(Sized {
                        budget: models as usize,
                        class: Some(class),
                        reserved: None,
                    });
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
            return Some(Sized { budget: size / 2, class: None, reserved: None });
        }
    }
    let fallback = heap_init().ok();
    if fallback.is_some() {
        note(b"[TIDE] memory: no sized heap; every model rides the tide\n");
    }
    fallback.map(|()| Sized { budget: 0, class: None, reserved: None })
}
