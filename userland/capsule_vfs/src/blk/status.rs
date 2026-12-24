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

// A store that fails to decode at boot used to become a silently empty
// /capsules. The code of the first failure is kept here so OP_STORE_STATUS can
// report it; later failures never overwrite the original evidence, and a
// later attempt that stages the whole store clears it, so a code always
// means the store is not all there.
use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use super::error::BlkError;

static STORE_STATUS: AtomicU32 = AtomicU32::new(0);

/// A store that loaded with damaged entries left out: usable, the rest of
/// it there. Its own code, apart from 9, a table that could not be decoded,
/// which the desktop once read as this and so said the rest had loaded.
pub const ENTRIES_LEFT_OUT: u32 = 14;

/// Set once boot staging has ended, loaded or given up. Until then a file
/// that is not there may simply not be loaded yet.
static SETTLED: AtomicBool = AtomicBool::new(false);

/// Set once the records the boot asks about first (`load::early`) have all
/// been walked and the ones that verified adopted.
static EARLY_SETTLED: AtomicBool = AtomicBool::new(false);

pub fn settle() {
    SETTLED.store(true, Ordering::Release);
}

pub fn settled() -> bool {
    SETTLED.load(Ordering::Acquire)
}

pub fn settle_early() {
    EARLY_SETTLED.store(true, Ordering::Release);
}

/// Whether a missing setup, settings or lock record is really absent. The
/// whole store settling says so too, loaded or given up on.
pub fn early_settled() -> bool {
    EARLY_SETTLED.load(Ordering::Acquire) || settled()
}

pub fn clear() {
    STORE_STATUS.store(0, Ordering::Relaxed);
}

/// A load that walked the whole table. What earlier attempts recorded was
/// transient and is cleared; what stands is whether any entry was left out
/// as damaged, which is corruption whatever the rest of the store did.
pub fn loaded(refused: usize) {
    clear();
    if refused > 0 {
        let _ = STORE_STATUS.compare_exchange(
            0,
            ENTRIES_LEFT_OUT,
            Ordering::Relaxed,
            Ordering::Relaxed,
        );
    }
}

pub fn record(err: &BlkError) {
    let _ = STORE_STATUS.compare_exchange(0, code(err), Ordering::Relaxed, Ordering::Relaxed);
}

pub fn current() -> u32 {
    STORE_STATUS.load(Ordering::Relaxed)
}

fn code(err: &BlkError) -> u32 {
    match err {
        BlkError::NoService => 1,
        BlkError::Transport(_) => 2,
        BlkError::ShortReply(_) => 3,
        BlkError::BadLength => 6,
        BlkError::Status(_) => 7,
        BlkError::Inval => 8,
        BlkError::BadContainer => 9,
        BlkError::Exists => 10,
        BlkError::NoMemory => 11,
        BlkError::NoSpace => 12,
        BlkError::Refused => 13,
    }
}
