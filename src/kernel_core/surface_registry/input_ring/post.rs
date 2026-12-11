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

//! Input posting: `post_input` for the kernel, `post_input_from` stamped
//! with the source of the poster, and `try_post_input` for interrupt context;
//! diagnostic kinds only bump counters; keys a code prompt takes stay out.

use core::sync::atomic::Ordering::{self, Relaxed};

use super::super::types::{InputEvent, RegistryError};
use super::posted_at::posted_ns;
use super::ring::{DIAG, KIND_DIAG_BASE, RING};
use super::ring_push::{published, push};
use super::source::{stamp, KERNEL};

/// The post of the kernel: source 0 (source.rs).
pub fn post_input(ev: InputEvent) -> Result<(), RegistryError> {
    post_stamped(ev, KERNEL, 0)
}

/// MkInputEventPost by `pid`: stamped with the source of its process, whatever
/// the poster wrote in bits 8 to 13 of `flags`.
pub fn post_input_from(pid: u32, ev: InputEvent) -> Result<(), RegistryError> {
    let group = super::sources::group_of(pid);
    post_stamped(ev, super::sources::source_of(pid), group)
}

/// `poster` is the thread group of the posting process, 0 for the kernel.
fn post_stamped(mut ev: InputEvent, source: u8, poster: u32) -> Result<(), RegistryError> {
    ev.flags = stamp(ev.flags, source);
    let (boot, hz) =
        (crate::sys::clock::BOOT_TSC.load(Relaxed), crate::sys::clock::TSC_HZ.load(Relaxed));
    let ticks = crate::sys::clock::rdtsc().saturating_sub(boot);
    ev.timestamp_ns = posted_ns(ticks, hz, crate::sys::clock::since_boot_ms());
    if ev.kind >= KIND_DIAG_BASE {
        let slot = (ev.kind - KIND_DIAG_BASE) as usize;
        if let Some(c) = DIAG.get(slot) {
            c.fetch_add(1, Ordering::Relaxed);
        }
        return Ok(());
    }
    // While the kernel asks the person for a code, their key presses are
    // its own and enter no ring (security/workbench/ask.rs).
    if crate::security::workbench::ask::takes(ev.kind, ev.code, poster) {
        return Ok(());
    }
    push(&mut RING.lock(), ev)?;
    published();
    Ok(())
}

/// `post_input` for interrupt context: `None`, with nothing posted, when the
/// the lock of ring is held. The lock is a spin lock that syscall paths take, so
/// a timer tick that waited on it could spin on the CPU whose interrupted
/// code holds it. The caller keeps the event and tries again next tick.
pub fn try_post_input(mut ev: InputEvent) -> Option<Result<(), RegistryError>> {
    ev.flags = stamp(ev.flags, KERNEL);
    let (boot, hz) =
        (crate::sys::clock::BOOT_TSC.load(Relaxed), crate::sys::clock::TSC_HZ.load(Relaxed));
    let ticks = crate::sys::clock::rdtsc().saturating_sub(boot);
    ev.timestamp_ns = posted_ns(ticks, hz, crate::sys::clock::since_boot_ms());
    let mut ring = RING.try_lock()?;
    let r = push(&mut ring, ev);
    drop(ring);
    if r.is_ok() {
        published();
    }
    Some(r)
}
