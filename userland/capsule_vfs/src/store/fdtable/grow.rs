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

//! How a file grows within the budget (budget.rs), and gives room back.

use alloc::vec::Vec;

use super::types::{StoreError, StoreResult, MAX_FILE_BYTES};
use super::{budget_size::limit, usage::counted};

/// Make room in `data` for `new_len` bytes, with `others` bytes held by every
/// other file. Grows by doubling where the budget and the heap allow it, so a
/// file written in small pieces is not copied on every piece. Where doubling
/// does not fit, it grows halfway from `new_len` to the room the budget has
/// left: each later step halves the gap, so a file filled to the budget is
/// copied a few times, not once a piece, and never takes more than half of
/// what the other files could still use. The exact length comes last; Full
/// where nothing fits. Other files count rounded down to FULL_STEP
/// (usage.rs): a refusal shows them no finer.
pub(super) fn grow(data: &mut Vec<u8>, new_len: usize, others: usize) -> StoreResult<()> {
    if new_len <= data.capacity() {
        return Ok(());
    }
    if new_len > MAX_FILE_BYTES {
        return Err(StoreError::Full);
    }
    let doubled = data.capacity().saturating_mul(2).clamp(new_len, MAX_FILE_BYTES);
    let room = limit().saturating_sub(counted(others)).min(MAX_FILE_BYTES);
    let halfway = new_len.saturating_add(room.saturating_sub(new_len) / 2);
    for want in [doubled, halfway, new_len] {
        let fits = counted(others).checked_add(want).is_some_and(|total| total <= limit());
        if fits && moved(data, want) {
            return Ok(());
        }
    }
    Err(StoreError::Full)
}

/// Move `data` into an allocation of `capacity` bytes, made fallibly, and
/// clear the bytes left behind before their block goes back to the heap. A
/// reserve on the Vec itself would let the allocator copy and free the old
/// block with the bytes of the file still in it.
fn moved(data: &mut Vec<u8>, capacity: usize) -> bool {
    let mut next = Vec::new();
    if next.try_reserve_exact(capacity).is_err() {
        return false;
    }
    next.extend_from_slice(data);
    super::zeroize::zeroize(data);
    *data = next;
    true
}

/// Room past the length of a file worth giving back: less is left as it is, so
/// a small file is not copied on every close.
const TRIM_SLACK: usize = 64 << 10;

/// The room past the length of `data` given back, once its writer closes it.
/// A file written a piece at a time grows by doubling, so up to as much
/// again as it holds stays allocated, and the budget counts what is
/// allocated: packs written 60 KiB at a time, 1.4 GiB of them, held the
/// whole 2 GiB of an 8 GiB machine, and the next install was refused as
/// Full. The bytes move, cleared behind them, to an allocation of their
/// length made fallibly; with no such room the file keeps the one it has.
pub(super) fn trim(data: &mut Vec<u8>) {
    if data.capacity() - data.len() < TRIM_SLACK {
        return;
    }
    let len = data.len();
    let _ = moved(data, len);
}

/// A copy of `src` made within the budget, or Full.
pub(super) fn copy_of(src: &[u8], others: usize) -> StoreResult<Vec<u8>> {
    let mut data = Vec::new();
    grow(&mut data, src.len(), others)?;
    data.extend_from_slice(src);
    Ok(data)
}
