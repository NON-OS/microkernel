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
    /// No room was given to read the head into: nothing is known.
    NoRoom,
    /// Two reads of the head answered otherwise: nothing is known.
    Unsteady,
}

/// A head that `first` found to differ is read `again` before the disk is
/// failed for the boot on it: a disk that differs both times differs, and
/// one whose second read agrees, or fails, is asked again on the next pass,
/// so one read that came back wrong does not refuse every write of the boot.
pub(super) fn confirmed<E>(first: Head<E>, again: impl FnOnce() -> Head<E>) -> Head<E> {
    match first {
        Head::Differs => match again() {
            Head::Agrees => Head::Unsteady,
            other => other,
        },
        other => other,
    }
}

/// The bytes of room `head_verdict` needs for `copy`: whole sectors.
pub(super) fn room_for(copy: &[u8]) -> usize {
    copy.len().div_ceil(SECTOR).saturating_mul(SECTOR)
}

/// `copy` against the disk, read into `room` by `read(sector, out)` from
/// the first sector of the store, `CHUNK` sectors at most a read. The room
/// is filled first, and a buffer a failed read left is never compared, so a
/// short or failed read cannot agree. The caller allocates the room, and
/// may fail to: this allocates nothing.
pub(super) fn head_verdict<E>(
    copy: &[u8],
    room: &mut [u8],
    mut read: impl FnMut(u64, &mut [u8]) -> Result<(), E>,
) -> Head<E> {
    if copy.is_empty() {
        return Head::Differs;
    }
    let Some(disk) = room.get_mut(..room_for(copy)) else { return Head::NoRoom };
    disk.fill(0xA5);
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
