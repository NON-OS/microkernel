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

//! What the desktop says of the boot disk, read from the kernel record
//! (src/hardware/block_device/disk_record.rs): version 1, the state, why
//! saving is off, and zero. Pure, so desktop_proofs holds it;
//! every line fits a toast whole (TOAST_TEXT_MAX).

/// Said once the disk has been on its way a while (server/disk_health.rs).
pub const WAITING_LINE: &[u8] = "Waiting for the NØNOS disk; nothing saved yet".as_bytes();
/// Said while no disk carries NONOS that may be kept; a disk found later
/// takes it down (server/disk_health.rs).
pub const NO_DISK_LINE: &[u8] = "Saving off: no NØNOS disk to keep".as_bytes();
/// Said in place of NO_DISK_LINE once a disk is kept after all.
pub const KEPT_LINE: &[u8] = "Saving on: the NØNOS disk is kept".as_bytes();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiskWord {
    /// A disk the kernel may keep cannot say yet.
    Waiting,
    /// Kept: nothing to say here.
    Settled,
    /// No disk carries NONOS that may be kept, for now: a stick a driver is
    /// still looking for may yet be kept.
    NoDisk,
    /// Saving is off for the boot, and why.
    Off(&'static [u8]),
}

/// The word for `record`; None for a record this desktop cannot read.
pub fn disk_word(record: &[u8]) -> Option<DiskWord> {
    match record {
        [1, 0, 0, 0] => Some(DiskWord::Waiting),
        [1, 1, 0, 0] => Some(DiskWord::Settled),
        [1, 3, 0, 0] => Some(DiskWord::NoDisk),
        [1, 2, why, 0] => off_line(*why).map(DiskWord::Off),
        _ => None,
    }
}

fn off_line(why: u8) -> Option<&'static [u8]> {
    match why {
        1 => Some(b"Saving off: boot disk holds another store"),
        2 => Some(b"Saving off: a disk driver stopped"),
        3 => Some("Saving off: boot disk has no NØNOS store".as_bytes()),
        4 => Some(b"Saving off: the boot disk controller left"),
        _ => None,
    }
}
