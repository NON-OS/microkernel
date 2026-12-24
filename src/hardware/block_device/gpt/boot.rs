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

//! The boot media record of the loader (`BootMedia`, forty bytes) read for what
//! the disk choice needs: the GPT partition the loader came from, by its
//! GUID, its index in the table and its extent, and whether it came
//! through USB. An MBR partition, or no partition, names none.

use super::bytes::{le32, le64};

/// Byte 4: the table; byte 5: what the signature is; 24..40: the signature.
const TABLE_GPT: u8 = 2;
const SIGNATURE_GUID: u8 = 2;
const RECORD_LEN: usize = 40;
/// The flag of a USB node on the volume path of the loader, bytes 6..8.
const MEDIA_USB: u16 = 1;

/// The partition the loader was read from, as its record names it: a disk
/// is the boot disk only when the entry at its index matches every field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Booted {
    pub(crate) guid: [u8; 16],
    /// The index of the entry in its table, from 1.
    pub(crate) number: u32,
    pub(crate) start: u64,
    pub(crate) sectors: u64,
    /// The loader came through USB.
    pub(crate) usb: bool,
}

/// The partition of a GPT record; `None` for any other record, and for one
/// with no index or no sectors, which no entry can match.
pub(crate) fn booted(record: &[u8]) -> Option<Booted> {
    let guid = boot_guid(record)?;
    let (number, start, sectors) = (le32(record, 0), le64(record, 8), le64(record, 16));
    let usb = u16::from_le_bytes([record[6], record[7]]) & MEDIA_USB != 0;
    (number != 0 && sectors != 0).then_some(Booted { guid, number, start, sectors, usb })
}

pub(crate) fn boot_guid(record: &[u8]) -> Option<[u8; 16]> {
    if record.len() != RECORD_LEN || record[4] != TABLE_GPT || record[5] != SIGNATURE_GUID {
        return None;
    }
    let mut guid = [0u8; 16];
    guid.copy_from_slice(&record[24..40]);
    // An all-zero GUID is no partition at all, and would match unused slots.
    (guid != [0; 16]).then_some(guid)
}

/// Whether `array`, the entry array of the believed header (`count`
/// entries of `size` bytes), holds the partition of `boot` at its index:
/// a used entry with its GUID, starting at its start and as long as it.
/// A table that copies the GUID alone, or puts it at another index or
/// extent, does not.
pub(crate) fn names(array: &[u8], count: u32, size: u32, boot: &Booted) -> bool {
    let Some(index) = boot.number.checked_sub(1).filter(|&i| i < count) else { return false };
    let at = usize::try_from(index).ok().zip(usize::try_from(size).ok());
    let Some(e) = at.and_then(|(i, n)| array.get(i.checked_mul(n)?..)?.get(..128)) else {
        return false;
    };
    let (first, last) = (le64(e, 32), le64(e, 40));
    let sectors = last.checked_sub(first).and_then(|n| n.checked_add(1));
    e[..16] != [0; 16]
        && e[16..32] == boot.guid
        && first == boot.start
        && sectors == Some(boot.sectors)
}
