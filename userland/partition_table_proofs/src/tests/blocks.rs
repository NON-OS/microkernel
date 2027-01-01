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

//! A table laid in the own blocks of a disk, 1, 2 or 4 KiB, as a stick of
//! 4096-byte blocks carries the one firmware boots, read as the kernel reads
//! it in 512-byte sectors (read.rs `in_blocks`): held in its blocks first,
//! then told in sectors and believed by `choose` like any other table.

use alloc::vec;
use alloc::vec::Vec;

use super::build::{put32, put64, Part};
use crate::check;
use crate::hardware::block_device::gpt::blocks::{
    array_at, in_sectors, record_in_sectors, PER_BLOCK,
};
use crate::hardware::block_device::gpt::crc32::crc32;
use crate::hardware::block_device::gpt::places::{NONOS_DATA, NONOS_PLAN, NONOS_STORE};
use crate::hardware::block_device::gpt::{choose, layout, Held, Layout, Table};

const BLOCKS: u64 = 1024;
const ARRAY_BYTES: usize = 128 * 128;

/// Partitions in blocks: the store, the plan and the data.
const PARTS: [Part; 3] = [(NONOS_STORE, 32, 63), (NONOS_PLAN, 64, 65), (NONOS_DATA, 80, 1000)];

/// A disk of `BLOCKS` blocks of `per` sectors naming `PARTS`, laid in those
/// blocks as a partitioning tool lays it on a disk of that block size.
fn disk(per: u64) -> Vec<u8> {
    disk_of(per, &PARTS)
}

/// The same disk naming `parts`, each in blocks.
pub(super) fn disk_of(per: u64, parts: &[Part]) -> Vec<u8> {
    let block = per as usize * 512;
    let array_blocks = ARRAY_BYTES.div_ceil(block) as u64;
    let mut image = vec![0u8; BLOCKS as usize * block];
    image[446 + 4] = 0xEE;
    put32(&mut image, 446 + 8, 1);
    put32(&mut image, 446 + 12, (BLOCKS - 1) as u32);
    image[510] = 0x55;
    image[511] = 0xAA;
    let mut array = vec![0u8; ARRAY_BYTES];
    for (i, (kind, first, last)) in parts.iter().enumerate() {
        let e = &mut array[i * 128..][..128];
        e[..16].copy_from_slice(kind);
        e[16..32].fill(i as u8 + 1);
        put64(e, 32, *first);
        put64(e, 40, *last);
    }
    let backup_array = BLOCKS - 1 - array_blocks;
    for (own, other, at) in [(1, BLOCKS - 1, 2), (BLOCKS - 1, 1, backup_array)] {
        image[at as usize * block..][..ARRAY_BYTES].copy_from_slice(&array);
        let h = &mut image[own as usize * block..][..512];
        h[..8].copy_from_slice(b"EFI PART");
        put32(h, 8, 0x0001_0000);
        put32(h, 12, 92);
        put64(h, 24, own);
        put64(h, 32, other);
        put64(h, 40, 2 + array_blocks);
        put64(h, 48, backup_array - 1);
        h[56..72].copy_from_slice(b"nonos-test-disk!");
        put64(h, 72, at);
        put32(h, 80, 128);
        put32(h, 84, 128);
        put32(h, 88, crc32(&array));
        let crc = crc32(&h[..92]);
        put32(h, 16, crc);
    }
    image
}

fn sector(image: &[u8], lba: u64) -> &[u8] {
    &image[lba as usize * 512..][..512]
}

/// What read.rs `in_blocks` does over the disk, with reads from memory.
fn in_blocks(image: &[u8], per: u64) -> Option<Table> {
    let sectors = (image.len() / 512) as u64;
    let blocks = sectors / per;
    let held = |lba: u64, own: u64| {
        let h = sector(image, lba);
        let (at, bytes) = array_at(h, per, own)?;
        in_sectors(h, &image[at as usize * 512..][..bytes], per)
    };
    let (first, last) = (held(per, 1), held((blocks - 1) * per, blocks - 1));
    if first.is_none() && last.is_none() {
        return None;
    }
    let none = || ([0u8; 512], Vec::new());
    let ((p, pa), (k, ka)) = (first.unwrap_or_else(none), last.unwrap_or_else(none));
    let primary_array = u64::from_le_bytes(p[72..80].try_into().unwrap());
    let table = choose((sector(image, 0), &p[..], &k[..]), sectors, |h| {
        Ok::<_, ()>(if h.entries_lba == primary_array { pa.clone() } else { ka.clone() })
    })
    .ok()?;
    matches!(table, Table::Named(..)).then_some(table)
}

fn spans(t: &Option<Table>) -> Vec<(u64, u64)> {
    match t {
        Some(Table::Named(entries, _)) => entries.iter().map(|e| (e.first, e.last)).collect(),
        _ => Vec::new(),
    }
}

fn held(t: &Option<Table>) -> Option<Held> {
    match t {
        Some(Table::Named(_, h)) => Some(*h),
        _ => None,
    }
}

#[test]
fn a_table_in_blocks_is_not_a_table_in_sectors() {
    for per in PER_BLOCK {
        assert!(matches!(check::table(&disk(per)), Some(Table::Unbelieved)), "per {per}");
    }
}

#[test]
fn a_table_in_blocks_names_its_partitions_in_whole_blocks_of_sectors() {
    for per in PER_BLOCK {
        let t = in_blocks(&disk(per), per);
        assert_eq!(held(&t), Some(Held::Primary), "per {per}");
        let want: Vec<(u64, u64)> =
            PARTS.iter().map(|&(_, first, last)| (first * per, (last + 1) * per - 1)).collect();
        assert_eq!(spans(&t), want, "per {per}");
        let Some(Table::Named(entries, h)) = t else { unreachable!() };
        let Layout::At { places, named: true, .. } = layout(Table::Named(entries, h)) else {
            panic!("per {per}: the NONOS places are not named")
        };
        assert_eq!(places.store.first, 32 * per);
        assert_eq!(places.store.sectors, 32 * per);
    }
}

#[test]
fn a_damaged_primary_in_blocks_falls_to_the_backup() {
    let mut image = disk(8);
    image[4096 + 16] ^= 1;
    let t = in_blocks(&image, 8);
    assert_eq!(held(&t), Some(Held::Backup));
    assert_eq!(spans(&t)[0], (256, 511));
}

#[test]
fn a_damaged_array_in_blocks_names_nothing() {
    let mut image = disk(8);
    image[2 * 4096 + 32] ^= 1;
    let backup_array = (BLOCKS - 1 - 4) as usize;
    image[backup_array * 4096 + 32] ^= 1;
    assert!(in_blocks(&image, 8).is_none());
}

#[test]
fn a_header_read_at_another_block_than_its_own_is_not_held() {
    let image = disk(8);
    assert!(array_at(sector(&image, 8), 8, 2).is_none());
    assert!(array_at(sector(&image, 8), 8, 1).is_some());
}

#[test]
fn a_table_is_read_only_in_the_blocks_it_was_laid_in() {
    assert!(in_blocks(&disk(8), 4).is_none());
    assert!(in_blocks(&disk(8), 2).is_none());
    assert!(in_blocks(&disk(2), 8).is_none());
}

#[test]
fn a_header_whose_array_crc_does_not_hold_is_not_told_in_sectors() {
    let image = disk(8);
    let h = sector(&image, 8);
    let (at, bytes) = array_at(h, 8, 1).unwrap();
    let mut a = image[at as usize * 512..][..bytes].to_vec();
    a[40] ^= 1;
    assert!(in_sectors(h, &a, 8).is_none());
}

#[test]
fn a_block_past_what_sectors_tell_is_not_told() {
    let mut image = disk(8);
    let mut array = image[2 * 4096..][..ARRAY_BYTES].to_vec();
    put64(&mut array, 40, u64::MAX / 4);
    image[2 * 4096..][..ARRAY_BYTES].copy_from_slice(&array);
    let h = &mut image[4096..][..512];
    put32(h, 88, crc32(&array));
    h[16..20].fill(0);
    let crc = crc32(&h[..92]);
    put32(h, 16, crc);
    let (at, bytes) = array_at(&image[4096..][..512], 8, 1).unwrap();
    assert!(in_sectors(&image[4096..][..512], &image[at as usize * 512..][..bytes], 8).is_none());
}

const READ: &str = include_str!("../../../../src/hardware/block_device/gpt/read.rs");

// Firmware that booted a stick of blocks counts the partition of the loader
// in those blocks (its Hard Drive node), while the table is told in sectors:
// the record told in sectors names the same partition, start and length.
#[test]
fn a_loader_record_in_blocks_names_the_partition_told_in_sectors() {
    for per in PER_BLOCK {
        let told = spans(&in_blocks(&disk(per), per));
        for (&(_, first, last), &(start, end)) in PARTS.iter().zip(&told) {
            let record = record_in_sectors(first, last - first + 1, per);
            assert_eq!(record, Some((start, end - start + 1)), "per {per}");
            assert_ne!((first, last - first + 1), (start, end - start + 1), "per {per}");
        }
    }
    assert_eq!(record_in_sectors(u64::MAX / 4, 1, 8), None);
    assert_eq!(record_in_sectors(1, u64::MAX / 4, 8), None);
}

// The stick of 4096-byte blocks never named the partition of the loader:
// the record, in blocks, was held up to a table told in sectors.
#[test]
fn a_table_read_in_blocks_holds_the_record_told_in_sectors() {
    let at = READ.find("fn in_blocks(").expect("in_blocks");
    let body = &READ[at..];
    let told = body.find("record_in_sectors(b.start, b.sectors, per)").expect("the record told");
    let named = body.find("named = boot.as_ref().is_some_and(|boot| names(").expect("named");
    assert!(told < named);
    assert!(body[told..].contains("Some(Booted { start, sectors, ..*b })"));
}
