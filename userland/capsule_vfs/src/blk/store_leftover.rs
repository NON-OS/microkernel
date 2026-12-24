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

//! Old extents a replacement could not zero once the table named the new
//! bytes. The replacement is done, so it answers success and leaves the
//! extent here; the next store write zeroes it before it places anything,
//! unless an entry has come to hold it since. The record lives as long as
//! this capsule: an extent left at power off keeps its old bytes, which no
//! entry names.

use core::sync::atomic::{AtomicU64, Ordering};

use nonos_libc::slice::bytes::debug_line;

use super::store_toc::TocEntry;

const SLOTS: usize = 8;
static OFFSET: [AtomicU64; SLOTS] = [const { AtomicU64::new(0) }; SLOTS];
static LEN: [AtomicU64; SLOTS] = [const { AtomicU64::new(0) }; SLOTS];

/// Keep the extent at `offset` for a later zeroing; said when every slot is
/// taken, and then left with its old bytes.
pub fn record(offset: u64, len: u64) {
    if len == 0 {
        return;
    }
    let free = (0..SLOTS).find(|&i| LEN[i].load(Ordering::Relaxed) == 0);
    let Some(i) = free else {
        let _ = debug_line(b"[VFS] an old extent kept its bytes: no room to note it");
        return;
    };
    OFFSET[i].store(offset, Ordering::Relaxed);
    LEN[i].store(len, Ordering::Relaxed);
}

/// Zero each extent noted that no entry of `entries` overlaps; one an entry
/// overlaps now holds that entry's bytes and is let go untouched. One whose
/// zeroing fails again stays noted.
pub fn sweep(entries: &[TocEntry], zero: &dyn Fn(u64, u64) -> bool) {
    for i in 0..SLOTS {
        let len = LEN[i].load(Ordering::Relaxed);
        if len == 0 {
            continue;
        }
        let offset = OFFSET[i].load(Ordering::Relaxed);
        let end = offset.saturating_add(len);
        let held =
            entries.iter().any(|e| e.offset < end && offset < e.offset.saturating_add(e.len));
        if held || zero(offset, len) {
            LEN[i].store(0, Ordering::Relaxed);
        }
    }
}
