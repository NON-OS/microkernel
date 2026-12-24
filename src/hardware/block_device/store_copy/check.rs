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

//! Whether the kept disk carries the store the loader read: compared once a
//! disk is kept, and the copy set aside when it does not.

use core::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use super::span::{SECTOR, STORE_BASE_LBA};
use super::{copy, span, LOCK};

/* The header and the table of contents, compared with those of a kept disk. */
const HEAD_SECTORS: u64 = 128;

const UNCHECKED: u8 = 0;
const AGREES: u8 = 1;
const SET_ASIDE: u8 = 2;
static STATE: AtomicU8 = AtomicU8::new(UNCHECKED);
/* One caller compares at a time; the others answer from the copy meanwhile. */
static CHECKING: AtomicBool = AtomicBool::new(false);
/* Comparisons a disk that would not be read has failed. */
static FAILED_CHECKS: AtomicU8 = AtomicU8::new(0);
/* A kept disk that cannot be read this many times is no longer asked: each failed read of a
 * USB stick can take its twelve seconds, and asking on every store read would stall the whole
 * store behind it. The copy goes on answering; writes still go to the disk. */
const MAX_FAILED_CHECKS: u8 = 3;
const GAVE_UP: u8 = 3;

/// Whether the copy was set aside for a kept disk with another store.
pub(super) fn set_aside() -> bool {
    STATE.load(Ordering::Acquire) == SET_ASIDE
}

/// Once a disk is kept, whether its store starts as the copy does; the copy
/// is set aside when it does not. A disk that cannot be read now is asked
/// again on a later read, up to `MAX_FAILED_CHECKS` times.
pub fn check_against_disk() {
    if STATE.load(Ordering::Acquire) != UNCHECKED
        || crate::hardware::block_device::chosen().is_none()
        || CHECKING.swap(true, Ordering::AcqRel)
    {
        return;
    }
    compare();
    CHECKING.store(false, Ordering::Release);
}

fn compare() {
    let Some(c) = copy() else { return };
    let len = c.len.min(HEAD_SECTORS as usize * SECTOR);
    let mut disk = alloc::vec![0u8; len.div_ceil(SECTOR) * SECTOR];
    for (i, chunk) in disk.chunks_mut(64 * SECTOR).enumerate() {
        let lba = STORE_BASE_LBA + (i * 64) as u64;
        if crate::hardware::block_device::read_store(lba, chunk).is_err() {
            // A the read of killed caller failed for its own end, never the disk (L81c).
            let n = u8::from(!super::super::wait::caller_gone());
            if FAILED_CHECKS.fetch_add(n, Ordering::AcqRel) + n >= MAX_FAILED_CHECKS {
                STATE.store(GAVE_UP, Ordering::Release);
                crate::sys::serial::println(
                    b"[STORE] the kept disk would not be read; the loader copy answers",
                );
            }
            return;
        }
    }
    let _held = LOCK.lock();
    let Some(mine) = span(STORE_BASE_LBA, len) else { return };
    let (state, line): (u8, &[u8]) = if mine[..] == disk[..len] {
        (AGREES, b"[STORE] the kept disk carries the store the loader read")
    } else {
        (SET_ASIDE, b"[STORE] the kept disk carries another store; the loader copy is set aside")
    };
    STATE.store(state, Ordering::Release);
    crate::sys::serial::println(line);
}
