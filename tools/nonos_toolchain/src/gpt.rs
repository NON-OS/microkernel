// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The GPT of a stick image: read with the checks a firmware makes, and
//! written back whole, both copies, for a disk of a new length.

use std::io::{Read, Seek, Write};

use crate::crc32::crc32;
use crate::error::PackError;
use crate::sectors::{read_at, u32_at, u64_at, write_at, SECTOR};
const HEADER_LEN: usize = 92;
const ENTRY_LEN: usize = 128;
// sgdisk writes 128; a larger array is refused before it is read in.
const MAX_ENTRIES: u32 = 1024;

const HEADER_SECTOR: usize = 512;

pub(crate) struct Table {
    header: [u8; HEADER_LEN],
    pub(crate) entries: Vec<u8>,
}

fn header(sector: &[u8], lba: u64, alternate: u64) -> Result<[u8; HEADER_LEN], PackError> {
    let mut h: [u8; HEADER_LEN] = sector
        .get(..HEADER_LEN)
        .and_then(|s| s.try_into().ok())
        .ok_or(PackError::Table("header", lba))?;
    let crc = u32_at(&h, 16);
    h[16..20].fill(0);
    let whole = h[..8] == *b"EFI PART" && u32_at(&h, 12) == 92 && crc32(&h) == crc;
    if !whole || u64_at(&h, 24) != lba || u64_at(&h, 32) != alternate {
        return Err(PackError::Table("header at lba", lba));
    }
    h[16..20].copy_from_slice(&crc.to_le_bytes());
    if u32_at(&h, 84) as usize != ENTRY_LEN || !(1..=MAX_ENTRIES).contains(&u32_at(&h, 80)) {
        return Err(PackError::Table("entry shape at lba", lba));
    }
    Ok(h)
}

impl Table {
    // Both copies must be whole and equal, the backup in the last sector,
    // or the table a firmware falls back to would differ from the one
    // written here.
    pub(crate) fn read<F: Read + Seek>(img: &mut F, sectors: u64) -> Result<Table, PackError> {
        let last = sectors.checked_sub(1).ok_or(PackError::Table("image sectors", sectors))?;
        let primary = header(&read_at(img, 1, HEADER_SECTOR)?, 1, last)?;
        let backup = header(&read_at(img, last, HEADER_SECTOR)?, last, 1)?;
        if u64_at(&primary, 72) != 2 {
            return Err(PackError::Table("primary entries at lba", u64_at(&primary, 72)));
        }
        let count =
            usize::try_from(u32_at(&primary, 80)).map_err(|_| PackError::Table("entries", 0))?;
        let entries = read_at(img, 2, count * ENTRY_LEN)?;
        if crc32(&entries) != u32_at(&primary, 88) || primary[56..72] != backup[56..72] {
            return Err(PackError::Table("entries at lba", u64_at(&primary, 72)));
        }
        if read_at(img, u64_at(&backup, 72), entries.len())? != entries
            || primary[80..92] != backup[80..92]
        {
            return Err(PackError::Table("backup entries at lba", u64_at(&backup, 72)));
        }
        Ok(Table { header: primary, entries })
    }

    pub(crate) fn array_sectors(&self) -> u64 {
        u64::try_from(self.entries.len()).map_or(u64::MAX, |n| n.div_ceil(SECTOR))
    }

    pub(crate) fn used(&self) -> impl Iterator<Item = (usize, [u8; 16], u64, u64)> + '_ {
        self.entries.chunks_exact(ENTRY_LEN).enumerate().filter_map(|(i, e)| {
            let kind: [u8; 16] = e[..16].try_into().ok()?;
            (kind != [0; 16]).then(|| (i, kind, u64_at(e, 32), u64_at(e, 40)))
        })
    }

    pub(crate) fn free(&mut self) -> Option<&mut [u8]> {
        self.entries.chunks_exact_mut(ENTRY_LEN).find(|e| e[..16] == [0; 16])
    }

    pub(crate) fn write<F: Write + Seek>(
        &mut self,
        img: &mut F,
        sectors: u64,
    ) -> Result<(), PackError> {
        let short = || PackError::Table("image sectors", sectors);
        let last = sectors.checked_sub(1).ok_or_else(short)?;
        let array_lba = last.checked_sub(self.array_sectors()).ok_or_else(short)?;
        let last_usable = array_lba.checked_sub(1).ok_or_else(short)?;
        let crc = crc32(&self.entries);
        let mut backup = self.header;
        for (h, me, other, array) in
            [(&mut backup, last, 1, array_lba), (&mut self.header, 1, last, 2)]
        {
            h[24..32].copy_from_slice(&me.to_le_bytes());
            h[32..40].copy_from_slice(&other.to_le_bytes());
            h[48..56].copy_from_slice(&last_usable.to_le_bytes());
            h[72..80].copy_from_slice(&array.to_le_bytes());
            h[88..92].copy_from_slice(&crc.to_le_bytes());
            h[16..20].fill(0);
            let sum = crc32(&h[..]);
            h[16..20].copy_from_slice(&sum.to_le_bytes());
        }
        write_at(img, array_lba, &self.entries)?;
        write_at(img, last, &backup)?;
        write_at(img, 2, &self.entries)?;
        write_at(img, 1, &self.header)
    }
}
