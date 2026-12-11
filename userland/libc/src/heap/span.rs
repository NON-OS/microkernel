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

//! The region of the heap, mapped in pieces. `MkMmap` backs and zeroes every page
//! before it returns, and a tick taken in the kernel never switches threads,
//! so one call holds its CPU to its last page: a 2.2 GiB heap stopped a
//! one-CPU guest for 15 s. Pieces of
//! `PIECE` return to user mode between them, where a tick may preempt, so
//! no heap holds a CPU longer than one piece. The kernel hands each process
//! fresh ranges from a cursor that only moves up, so before anything is
//! freed the pieces meet end to end; one that does not meet the last, or
//! does not map, undoes every piece before it.

use core::sync::atomic::{AtomicI64, AtomicUsize, Ordering};

use crate::mem::{mk_mmap, mk_munmap};

/// Where the last `map` that failed stopped: the pieces it had mapped, the
/// pieces it wanted, and what the failing call returned (a negative errno,
/// or the address it mapped that did not meet the last piece).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub mapped: usize,
    pub wanted: usize,
    pub returned: i64,
}

static MAPPED: AtomicUsize = AtomicUsize::new(0);
static WANTED: AtomicUsize = AtomicUsize::new(0);
static RETURNED: AtomicI64 = AtomicI64::new(0);

/// The last refused `map`, if any was: for a capsule to say why its heap
/// was not made.
pub fn last_refusal() -> Option<Refusal> {
    let wanted = WANTED.load(Ordering::Relaxed);
    (wanted > 0).then(|| Refusal {
        mapped: MAPPED.load(Ordering::Relaxed),
        wanted,
        returned: RETURNED.load(Ordering::Relaxed),
    })
}

fn refused(mapped: usize, bytes: usize, returned: i64) {
    MAPPED.store(mapped, Ordering::Relaxed);
    WANTED.store(bytes.div_ceil(PIECE), Ordering::Relaxed);
    RETURNED.store(returned, Ordering::Relaxed);
}

/// 64 MiB, 16 384 pages: well under the kernel `MAX_MMAP_SIZE` (1 GiB), and
/// a call short enough that the processes it holds back wait for it less
/// than a second even under emulation.
pub(super) const PIECE: usize = 64 << 20;
/// Read and write; only `prot` selects the page flags.
const PROT: i32 = 0x1 | 0x2;
/// Private and anonymous, which the microkernel ignores.
const FLAGS: i32 = 0x02 | 0x20;
const USERSPACE_MAX: usize = 0x0000_7FFF_FFFF_FFFF;

/// The base of `bytes` of fresh, contiguous, writable memory. Up to `PIECE`
/// this is one call.
pub(super) fn map(bytes: usize) -> Option<*mut u8> {
    let base = match raw(bytes.min(PIECE)) {
        Ok(p) => p,
        Err(r) => {
            refused(0, bytes, r);
            return None;
        }
    };
    let mut done = bytes.min(PIECE);
    while done < bytes {
        let len = (bytes - done).min(PIECE);
        match raw(len) {
            Ok(p) if p as usize == base as usize + done => done += len,
            other => {
                let returned = match other {
                    Ok(p) => {
                        mk_munmap(p, len);
                        p as i64
                    }
                    Err(r) => r,
                };
                refused(done / PIECE, bytes, returned);
                undo(base, done);
                return None;
            }
        }
    }
    Some(base)
}

pub(super) fn piece(len: usize) -> Option<*mut u8> {
    raw(len).ok()
}

/// One mapping of `len` bytes, or what the call returned instead.
fn raw(len: usize) -> Result<*mut u8, i64> {
    let p = mk_mmap(core::ptr::null_mut(), len, PROT, FLAGS, -1, 0);
    match !p.is_null() && (p as i64) >= 0 && p as usize <= USERSPACE_MAX {
        true => Ok(p),
        false => Err(p as i64),
    }
}

/* Unmap the pieces of `done` bytes from `base`, each as it was mapped. */
fn undo(base: *mut u8, done: usize) {
    let mut at = 0;
    while at < done {
        let len = (done - at).min(PIECE);
        mk_munmap(base.wrapping_add(at), len);
        at += len;
    }
}
