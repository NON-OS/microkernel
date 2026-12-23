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

//! What a disk holds where an install writes first and where a volume
//! starts: both GPT copies with the MBR, the first 64 KiB past the primary
//! array, where file systems keep a superblock, and the disk plan with the
//! key header. Taken when the disk is scanned, and read again before an
//! install writes, it tells the disk chosen from one swapped in, unless
//! both hold the same bytes in these sectors, as two blank disks do.

use alloc::vec::Vec;

use nonos_disk_map::PLAN_LBA;

use crate::gpt::ARRAY_SECTORS;
use crate::sink::{BlockSink, SinkError, SECTOR_SIZE};

// The MBR, the primary header, its array and 64 KiB past it.
const HEAD_SECTORS: u64 = 2 + ARRAY_SECTORS + 128;
// A count past what memory holds.
const EINVAL: i32 = -22;

/// BLAKE3 over those sectors of a disk of `total` sectors. A disk too
/// small for the plan sectors, which no install fits, is read up to them.
pub fn fingerprint(sink: &mut dyn BlockSink, total: u64) -> Result<[u8; 32], SinkError> {
    let mut hasher = blake3::Hasher::new();
    for (lba, sectors) in runs(total) {
        let len = usize::try_from(sectors).map_err(|_| SinkError(EINVAL))?;
        let bytes = len.checked_mul(SECTOR_SIZE).ok_or(SinkError(EINVAL))?;
        let mut buf = alloc::vec![0u8; bytes];
        sink.read_at(lba, &mut buf)?;
        hasher.update(&buf);
    }
    Ok(*hasher.finalize().as_bytes())
}

// The runs of a disk of `total` sectors the print covers, each a first
// sector and a count.
fn runs(total: u64) -> Vec<(u64, u64)> {
    let backup = ARRAY_SECTORS + 1;
    let tail = total.checked_sub(backup).filter(|&t| t >= HEAD_SECTORS);
    let mut runs = alloc::vec![(0, HEAD_SECTORS.min(total))];
    if let Some(tail) = tail {
        if tail >= PLAN_LBA + 2 {
            runs.push((PLAN_LBA, 2));
        }
        runs.push((tail, backup));
    }
    runs.retain(|r| r.1 > 0);
    runs
}

// Whether sectors `first` to `end` touch the print of a disk of `total`.
pub(super) fn in_print(total: u64, (first, end): (u64, u64)) -> bool {
    runs(total).iter().any(|&(lba, n)| first < lba.saturating_add(n) && lba < end)
}
