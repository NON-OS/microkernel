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

//! Debug ring writers: `dbg_emit` stores a tag, the low TSC word and up to
//! 16 payload bytes in the next slot, with `u64` and two-`u64` forms.

use core::sync::atomic::{compiler_fence, Ordering};

use super::storage::ring;
use super::types::{MAGIC, RING_MASK};

#[inline(never)]
pub fn dbg_emit(tag: u32, payload: &[u8]) {
    let ring = ring();
    ring.magic.store(MAGIC, Ordering::Relaxed);
    let idx = (ring.head.fetch_add(1, Ordering::Relaxed) & RING_MASK) as usize;
    let entry = &ring.entries[idx];
    entry.tag.store(tag, Ordering::Relaxed);
    entry.ts.store(read_tsc_lo(), Ordering::Relaxed);
    entry.cpu.store(0, Ordering::Relaxed);
    entry.pid.store(0, Ordering::Relaxed);
    for (i, byte) in entry.payload.iter().enumerate() {
        byte.store(payload.get(i).copied().unwrap_or(0), Ordering::Relaxed);
    }
    compiler_fence(Ordering::Release);
}

#[inline(never)]
pub fn dbg_emit_u64(tag: u32, v: u64) {
    dbg_emit(tag, &v.to_le_bytes());
}

#[inline(never)]
pub fn dbg_emit_2u64(tag: u32, a: u64, b: u64) {
    let mut buf = [0u8; 16];
    buf[..8].copy_from_slice(&a.to_le_bytes());
    buf[8..].copy_from_slice(&b.to_le_bytes());
    dbg_emit(tag, &buf);
}

#[inline(always)]
fn read_tsc_lo() -> u32 {
    let lo: u32;
    // SAFETY: RDTSC reads the time-stamp counter into EDX:EAX and touches no
    // memory; the kernel never sets CR4.TSD, so it does not fault.
    unsafe {
        core::arch::asm!("rdtsc", out("eax") lo, out("edx") _, options(nomem, nostack));
    }
    lo
}
