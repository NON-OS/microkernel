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

//! Whether the boot disk starts as the loader copy of the store does: the
//! header, the table of contents and the first entry bytes, 129 sectors or
//! all the copy holds when it is shorter. Pure, so `kernel_proofs` holds it.

use alloc::vec;

/// Sectors compared, from the first of the store.
pub(super) const HEAD_SECTORS: usize = 129;
const SECTOR: usize = 512;
/// The most sectors one read asks: what every block driver serves at once.
const CHUNK: usize = 64;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Head<E> {
    Agrees,
    Differs,
    /// A read failed: nothing is known of the disk, whatever came back.
    ReadFailed(E),
}

/// `copy` against the disk, read by `read(sector, out)` from the first
/// sector of the store, `CHUNK` sectors at most a read. A buffer a failed
/// read left is never compared, so a short or failed read cannot agree.
pub(super) fn head_verdict<E>(
    copy: &[u8],
    mut read: impl FnMut(u64, &mut [u8]) -> Result<(), E>,
) -> Head<E> {
    if copy.is_empty() {
        return Head::Differs;
    }
    let mut disk = vec![0xA5u8; copy.len().div_ceil(SECTOR) * SECTOR];
    for (i, chunk) in disk.chunks_mut(CHUNK * SECTOR).enumerate() {
        let Some(first) = i.checked_mul(CHUNK).and_then(|s| u64::try_from(s).ok()) else {
            return Head::Differs;
        };
        if let Err(e) = read(first, chunk) {
            return Head::ReadFailed(e);
        }
    }
    if disk.get(..copy.len()) == Some(copy) {
        Head::Agrees
    } else {
        Head::Differs
    }
}
