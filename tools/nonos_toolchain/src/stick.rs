// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The `NONOS-TOOLS` partition laid onto a stick image past everything it
//! holds (adr/0024, region, "On the stick"): the image grows by the region,
//! and the table gains its entry with the backup moved to the new end.

use std::fs::OpenOptions;
use std::path::Path;

use crate::error::PackError;
use crate::gpt::Table;
use crate::records_check::same_records;
use crate::region::{records, region};
use crate::sectors::{read_at, write_at, SECTOR};

/// The tools partition type, d2f862a1-c9ef-4427-b765-b5abdb9e9002, as the
/// GPT stores it: the first three fields little endian.
pub const TOOLS_TYPE: [u8; 16] = [
    0xA1, 0x62, 0xF8, 0xD2, 0xEF, 0xC9, 0x27, 0x44, 0xB7, 0x65, 0xB5, 0xAB, 0xDB, 0x9E, 0x90, 0x02,
];
const TOOLS_NAME: &str = "NONOS-TOOLS";
// The region starts on a MiB, as sgdisk aligns a partition, which is
// also on the 4096-byte boundary the kernel requires.
const ALIGN_SECTORS: u64 = 2048;

/// The sectors the tools partition takes, first and last inclusive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extent {
    pub first: u64,
    pub last: u64,
}

/// Lay the region of `bundles` onto `image`, after checking that their
/// records are, byte for byte, `baked`: the records file the kernel of
/// the image is built with.
///
/// # Errors
///
/// `PackError::Records` when they differ, the refusal of `region`, or
/// `PackError::Table` for an image whose table cannot take the region.
pub fn stick(image: &Path, baked: &[u8], bundles: &[Vec<u8>]) -> Result<Extent, PackError> {
    same_records(baked, &records(bundles)?)?;
    let part = region(bundles)?;
    let io = |e: std::io::Error| PackError::Io(image.display().to_string(), e.to_string());
    let mut img = OpenOptions::new().read(true).write(true).open(image).map_err(io)?;
    let len = img.metadata().map_err(io)?.len();
    if len % SECTOR != 0 {
        return Err(PackError::Table("image length", len));
    }
    let sectors = len / SECTOR;
    let mut table = Table::read(&mut img, sectors)?;
    if let Some((i, ..)) = table.used().find(|u| u.1 == TOOLS_TYPE) {
        return Err(PackError::Table("tools partition already at slot", slot(i)));
    }
    let short = || PackError::Table("image sectors", sectors);
    let tail = table.array_sectors().checked_add(1).ok_or_else(short)?;
    let old_backup = sectors.checked_sub(tail).ok_or_else(short)?;
    if let Some((i, ..)) = table.used().find(|u| u.3 >= old_backup) {
        return Err(PackError::Table("partition past the usable end at slot", slot(i)));
    }
    let first = sectors.checked_next_multiple_of(ALIGN_SECTORS).ok_or_else(short)?;
    let count = u64::try_from(part.len()).map_err(|_| PackError::TooLarge(u64::MAX))? / SECTOR;
    let long = || PackError::Table("region sectors", count);
    let last = first.checked_add(count).and_then(|end| end.checked_sub(1)).filter(|_| count > 0);
    let last = last.ok_or_else(long)?;
    let total = last.checked_add(tail).and_then(|t| t.checked_add(1)).ok_or_else(long)?;
    let bytes = total.checked_mul(SECTOR).ok_or_else(long)?;
    let entry = table.free().ok_or(PackError::Table("no free slot of", 0))?;
    entry[..16].copy_from_slice(&TOOLS_TYPE);
    entry[16..32].copy_from_slice(&unique(baked));
    entry[32..40].copy_from_slice(&first.to_le_bytes());
    entry[40..48].copy_from_slice(&last.to_le_bytes());
    for (j, ch) in TOOLS_NAME.encode_utf16().enumerate() {
        entry[56 + j * 2..58 + j * 2].copy_from_slice(&ch.to_le_bytes());
    }
    // The old backup now lies between the last partition and the region;
    // zeroed, no firmware takes it for the table of a smaller disk.
    let zero = tail.checked_mul(SECTOR).and_then(|n| usize::try_from(n).ok()).ok_or_else(short)?;
    write_at(&mut img, old_backup, &vec![0u8; zero])?;
    img.set_len(bytes).map_err(io)?;
    write_at(&mut img, first, &part)?;
    table.write(&mut img, total)?;
    protect(&mut img, total)?;
    Ok(Extent { first, last })
}

// UEFI 2.10, 5.2.3: the protective MBR covers the whole disk, or all its
// 32-bit field holds, so the grown disk is grown there too.
fn protect(img: &mut std::fs::File, total: u64) -> Result<(), PackError> {
    let mut mbr = read_at(img, 0, 512)?;
    if mbr[450] != 0xEE || mbr[510..512] != [0x55, 0xAA] {
        return Err(PackError::Table("protective mbr type", u64::from(mbr[450])));
    }
    let size = u32::try_from(total.saturating_sub(1)).unwrap_or(u32::MAX);
    mbr[458..462].copy_from_slice(&size.to_le_bytes());
    write_at(img, 0, &mbr)
}

// Named by the records the region holds rather than drawn at random, so
// one set of bundles gives one image, as gpt_ids names the disk and ESP.
fn unique(baked: &[u8]) -> [u8; 16] {
    let digest = blake3::derive_key("nonos tools partition guid", baked);
    let mut g = [0u8; 16];
    g.copy_from_slice(&digest[..16]);
    g[7] = (g[7] & 0x0F) | 0x80;
    g[8] = (g[8] & 0x3F) | 0x80;
    g
}

fn slot(i: usize) -> u64 {
    u64::try_from(i).unwrap_or(u64::MAX)
}
