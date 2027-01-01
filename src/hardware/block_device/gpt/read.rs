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

//! The table off a disk: the protective MBR at LBA 0, the primary header
//! at LBA 1, the backup at the last LBA, then the array of the header
//! believed, read in requests no larger than every driver takes. A GPT
//! shown with no table to believe in sectors is read again as laid in
//! blocks of 1, 2 or 4 KiB, as firmware boots a stick of such blocks
//! (blocks.rs). Nothing here writes the disk.

use alloc::vec::Vec;

use super::blocks::{array_at, in_sectors, record_in_sectors, PER_BLOCK};
use super::boot::{names, Booted};
use super::choose::{choose, Table};
use super::header::{Header, SIGNATURE};
use crate::hardware::block_device::backend::Backend;
use crate::hardware::block_device::found::Found;
use crate::hardware::block_device::read::read_on;
use crate::hardware::block_device::BlockDeviceError;

/// Sixty-four sectors, what every block driver takes in one request.
const CHUNK: usize = 32 * 1024;

/// What the disk of `b`, of `sectors`, names, and whether its believed array holds
/// the partition of `boot` at its index (boot.rs `names`). A read the disk
/// refused is for the caller to judge, as for any other sector; a last LBA
/// the disk cannot serve is a disk without a backup, not a disk without a
/// table.
pub(crate) fn table(
    b: Backend,
    sectors: u64,
    boot: Option<&Booted>,
) -> Result<(Table, bool), BlockDeviceError> {
    let mut lba0 = [0u8; 512];
    read_on(b, 0, &mut lba0)?;
    let lba1 = sector(b, 1, false)?;
    let last = sector(b, sectors - 1, true)?;
    // No header in sectors: the table may be laid in blocks (blocks.rs).
    if lba1[..8] != SIGNATURE[..] && last[..8] != SIGNATURE[..] {
        if let Some(found) = laid_in_blocks(b, sectors, &lba0, boot)? {
            return Ok(found);
        }
    } else if (b.disk.by_table)() && laid_in_blocks(b, sectors, &lba0, boot)?.is_some() {
        // Two tables, one in sectors and one in blocks: neither is believed
        // where the table alone places anything.
        return Ok((Table::Unbelieved, false));
    }
    // The array choose reads last is the one it believes: the primary when
    // its entries hold, else the backup (choose.rs).
    let mut named = false;
    let table = choose((&lba0, &lba1, &last), sectors, |h| {
        let a = array(b, h)?;
        named = boot.is_some_and(|boot| names(&a, h.entries, h.entry_size, boot));
        Ok(a)
    })?;
    Ok((table, named))
}

fn array(b: Backend, h: &Header) -> Result<Vec<u8>, BlockDeviceError> {
    let len = h.array_sectors() as usize * 512;
    let mut array = Vec::new();
    // Memory short now is not a disk without a table: ask again later.
    array.try_reserve_exact(len).map_err(|_| BlockDeviceError::NotReady)?;
    array.resize(len, 0u8);
    for (i, chunk) in array.chunks_mut(CHUNK).enumerate() {
        read_on(b, h.entries_lba + (i * CHUNK / 512) as u64, chunk)?;
    }
    Ok(array)
}

/// Sector `lba`; a last sector the disk cannot serve is read as zeros, a
/// disk without a backup, not a disk without a table.
fn sector(b: Backend, lba: u64, last: bool) -> Result<[u8; 512], BlockDeviceError> {
    let mut s = [0u8; 512];
    if let Err(e) = read_on(b, lba, &mut s) {
        if !last || matches!(Found::of(e), Found::Refused(_)) {
            return Err(e);
        }
        s = [0u8; 512];
    }
    Ok(s)
}

/// The table of a disk of `sectors` laid in blocks of 4, 2 or 1 KiB, the
/// first size either of whose headers holds, told in sectors (blocks.rs).
fn laid_in_blocks(
    b: Backend,
    sectors: u64,
    lba0: &[u8; 512],
    boot: Option<&Booted>,
) -> Result<Option<(Table, bool)>, BlockDeviceError> {
    for per in PER_BLOCK {
        if sectors.is_multiple_of(per) && sectors / per > 2 {
            if let Some(found) = in_blocks(b, sectors, per, lba0, boot)? {
                return Ok(Some(found));
            }
        }
    }
    Ok(None)
}

/// The table of a disk of `sectors` laid in blocks of `per` sectors, told in
/// sectors (blocks.rs), when either of its headers holds in those blocks.
fn in_blocks(
    b: Backend,
    sectors: u64,
    per: u64,
    lba0: &[u8; 512],
    boot: Option<&Booted>,
) -> Result<Option<(Table, bool)>, BlockDeviceError> {
    let blocks = sectors / per;
    let first = held(b, &sector(b, per, false)?, per, 1)?;
    let last = held(b, &sector(b, (blocks - 1) * per, true)?, per, blocks - 1)?;
    if first.is_none() && last.is_none() {
        return Ok(None);
    }
    let none = || ([0u8; 512], Vec::new());
    let ((p, pa), (k, ka)) = (first.unwrap_or_else(none), last.unwrap_or_else(none));
    let primary_array = u64::from_le_bytes(p[72..80].try_into().unwrap_or([0; 8]));
    // The loader's record counts in the blocks of the disk, the table now in
    // sectors: the record is told in sectors too before the two are held up.
    let boot = boot.and_then(|b| {
        let (start, sectors) = record_in_sectors(b.start, b.sectors, per)?;
        Some(Booted { start, sectors, ..*b })
    });
    let mut named = false;
    let table = choose((lba0, &p, &k), sectors, |h| {
        let a = if h.entries_lba == primary_array { pa.clone() } else { ka.clone() };
        named = boot.as_ref().is_some_and(|boot| names(&a, h.entries, h.entry_size, boot));
        Ok::<_, BlockDeviceError>(a)
    })?;
    Ok(matches!(table, Table::Named(..)).then_some((table, named)))
}

/// A header and its array, told in sectors (blocks.rs `in_sectors`).
type Told = ([u8; 512], Vec<u8>);

/// Header `h` read at block `own` of a table in blocks of `per` sectors and
/// its array, told in sectors; None when it does not hold in those blocks.
fn held(b: Backend, h: &[u8; 512], per: u64, own: u64) -> Result<Option<Told>, BlockDeviceError> {
    let Some((at, bytes)) = array_at(h, per, own) else { return Ok(None) };
    let mut raw = Vec::new();
    raw.try_reserve_exact(bytes.div_ceil(512) * 512).map_err(|_| BlockDeviceError::NotReady)?;
    raw.resize(bytes.div_ceil(512) * 512, 0u8);
    for (i, chunk) in raw.chunks_mut(CHUNK).enumerate() {
        read_on(b, at + (i * CHUNK / 512) as u64, chunk)?;
    }
    Ok(in_sectors(h, &raw[..bytes], per))
}
