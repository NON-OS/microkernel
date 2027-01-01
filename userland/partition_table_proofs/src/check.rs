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

//! What the fuzz targets and the tests ask of the GPT reader, over a disk
//! image in memory: the reader never panics, a table it believes names only
//! partitions inside its usable range and the disk, with no two sharing a
//! sector, and the NONOS places it reads from a believed table lie on the
//! disk. `reseal` writes the CRCs a header and its array carry, so a fuzzer
//! reaches the entries behind them.

use alloc::vec::Vec;

use crate::hardware::block_device::drive::{asked, Answer};
use crate::hardware::block_device::gpt::crc32::crc32;
use crate::hardware::block_device::gpt::{choose, layout, Booted, Extent, Layout, Shown, Table};

const SECTOR: usize = 512;

/// Whether `image` names a table the reader believes, held to the
/// properties above, as is what the block layer makes of the image on every
/// kind of drive; what the fuzz targets call.
pub fn disk(image: &[u8]) -> bool {
    for by_table in [false, true] {
        drive(image, by_table, None);
    }
    matches!(table(image), Some(Table::Named(..)))
}

/// The table `image` names, held to the properties above.
pub(crate) fn table(image: &[u8]) -> Option<Table> {
    let sectors = (image.len() / SECTOR) as u64;
    let at =
        |lba: u64| image.get(lba as usize * SECTOR..(lba as usize + 1) * SECTOR).unwrap_or(&[]);
    let read = |lba: u64, n: u64| {
        let lo = (lba as usize).checked_mul(SECTOR)?;
        image.get(lo..lo.checked_add((n as usize).checked_mul(SECTOR)?)?).map(<[u8]>::to_vec)
    };
    let table = choose((at(0), at(1), at(sectors.saturating_sub(1))), sectors, |h| {
        read(h.entries_lba, h.array_sectors()).ok_or(())
    })
    .ok()?;
    if let Table::Named(entries, held) = &table {
        let mut spans: Vec<(u64, u64)> = entries.iter().map(|e| (e.first, e.last)).collect();
        spans.sort_unstable();
        assert!(spans.iter().all(|&(lo, hi)| lo <= hi && hi < sectors), "{spans:?} on {sectors}");
        assert!(spans.windows(2).all(|w| w[0].1 < w[1].0), "overlap {spans:?}");
        if let Layout::At { places, named: true, shown, .. } =
            layout(Table::Named(entries.clone(), *held))
        {
            assert_eq!(shown, Shown::Named(*held));
            let on_disk = |x: Extent| x.end() <= sectors;
            assert!(
                on_disk(places.store) && on_disk(places.plan) && places.data.is_none_or(on_disk)
            );
            assert!(places.plan.sectors >= 2);
        }
    }
    Some(table)
}

/// What the block layer makes of `image`. A drive placed by its table alone
/// is kept only where a table placed it, with a data partition.
pub(crate) fn drive(image: &[u8], by_table: bool, loader: Option<&Booted>) -> Answer {
    let answer = asked(image, by_table, loader);
    if let Answer::Kept { places, tools, named, .. } = answer {
        let sectors = (image.len() / SECTOR) as u64;
        let on_disk = |x: Extent| x.end() <= sectors;
        assert!(tools.is_none_or(on_disk), "{tools:?} on {sectors}");
        if by_table {
            assert!(named && places.data.is_some(), "{places:?}");
        }
        if named {
            let parts = [Some(places.store), Some(places.plan), places.data];
            assert!(parts.into_iter().flatten().all(on_disk), "{places:?} on {sectors}");
        }
    }
    answer
}

/// Write the array CRC and then the header CRC of the header at block `lba`
/// of `unit` bytes, as a tool writing the table would; nothing when the
/// fields do not point inside the image.
pub fn reseal(image: &mut [u8], lba: usize, unit: usize) {
    let h = lba * unit;
    let Some(sector) = image.get(h..h + SECTOR) else { return };
    let le32 = |b: &[u8], o: usize| u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]);
    let le64 = |b: &[u8], o: usize| u64::from(le32(b, o)) | u64::from(le32(b, o + 4)) << 32;
    let (size, array_lba) = (le32(sector, 12) as usize, le64(sector, 72));
    let bytes = (le32(sector, 80) as usize).saturating_mul(le32(sector, 84) as usize);
    let start = (array_lba as usize).saturating_mul(unit);
    if let Some(array) =
        image.get(start..start.saturating_add(bytes)).filter(|_| bytes <= 128 * 1024)
    {
        let crc = crc32(array);
        image[h + 88..h + 92].copy_from_slice(&crc.to_le_bytes());
    }
    if (92..=SECTOR).contains(&size) {
        image[h + 16..h + 20].fill(0);
        let crc = crc32(&image[h..h + size]);
        image[h + 16..h + 20].copy_from_slice(&crc.to_le_bytes());
    }
}
